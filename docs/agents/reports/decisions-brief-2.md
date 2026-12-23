# Decisions brief 2 (Dec 23): every open question, answerable in one pass

This replaces the brief of Dec 3 (`decisions-brief-1.md`). It covers all 91 provisional readings in the
interpretation register (rows 1–45, 62 and 63–107), the other open questions (rows 46–61), and 7
readings that a worker or a review decided and you haven't confirmed (rows 108–114). Rows 1–62 keep their numbers
from the first brief.

It changes nothing in the engine or the register. Your answers do.

## How to answer

- One line is enough: "Accept all recommendations except 12 and 48." For each exception, say what you want
  instead. Each row's section gives the other options.
- **Keep** means the engine stays as it is. **Switch** means it changes to the alternative named.
- **Close call** means the sources point both ways. Accepting it means accepting the way it leans.
- **Confirm** (rows 108–114) means you agree with a decision already made.
- **Confidence.** *High*: a rule or ruling nearly settles it. *Medium*: the better-supported reading. *Low*: close
  to evenly split.

**If you're short of time**, read the two lists below, the only rows where the engine would change or where the
sources are nearly even. For all the others, the recommendation is to keep or confirm what is there, or
answers a question about how the project runs (rows 46–61).

## The rows to look at first

### Recommended switches (7)

| # | Question in one line | Recommendation | Confidence |
|---:|---|---|---|
| 12 | `entering-event-includes-its-controller-for-range`: a battle whose controller is out of range but whose protector is in range enters: does "whenever another permanent enters" see it? | switch (yes, it sees it) | medium |
| 46 | "If you do" after a replaced token creation: `reflexive-trigger-per-specified-token` against CR 118.12 | switch to 118.12 (option A) | high |
| 83 | `range-player-damage-events`: with a limited range of influence, does "whenever [a player] is dealt damage" (Grievous Wound) trigger when the damage source is out of range? | switch (treat players like permanents: an out-of-range source doesn't stop the trigger) | medium |
| 93 | `damage-life-loss-per-source`: two creatures damage a player at once: does Exquisite Blood trigger twice or once, for the total? | switch (one loss of life for each player, the total; Exquisite Blood triggers once) | medium |
| 95 | `together-targets-replaced-by-the-first-group`: a player picks targets that don't go together (Deadeye Tracker, cards from two graveyards): does the engine pick other targets, or ask again? | switch (keep the first targets chosen and ask the player to complete the group) | medium |
| 98 | `who-faces-a-dilemma`: who "faces a dilemma" for random modes, for modes an opponent chooses, and for copies (Seven of Nine)? | keep (whoever chooses the modes, at random included; nobody for a copy), but switch one part: a triggered ability removed after its modes were chosen still counts | high; medium for the switched part |
| 104 | `land-play-replaced-into-another-zone`: a land you play ends up in exile (Dryad Arbor with Containment Priest) or in the graveyard (Lotus Vale with no sacrifice): do "plays a land" abilities trigger? | switch (yes in both cases; now only the exiled land counts) | medium |

### Close calls (18)

| # | Question in one line | Recommendation | Confidence |
|---:|---|---|---|
| 2 | `static-effect-continuing-after-its-source-leaves-keeps-its-objects`: after Titania's Song leaves, does its lingering effect also catch artifacts that come later? | close call, lean switch (yes, it catches them) | low |
| 5 | `could-attack-if-its-cost-to-attack-could-be-paid`: Season of the Witch: "could" a creature under Propaganda attack, if its controller could have paid? | close call, lean keep (yes) | low |
| 6 | `could-block-judged-as-the-exchange-happens`: General Jarkeld's blocker swap: judged as it resolves, so a blocker tapped since can't switch? And is menace ignored? | keep for tapped blockers; close call, lean switch for menace (count it) | medium; low |
| 16 | `entry-order-chosen-before-control-changes`: creatures entering together under Gather Specimens: who orders their entry effects? | close call, lean switch (the new controller) | low |
| 22 | `entering-counter-addition-goes-to-the-controllers-part`: Hardened Scales' extra counter when two players put counters on an entering creature: always to the controller's part? | close call, lean switch (the controller chooses) | low |
| 29 | `minimum-total-cost-counts-symbols-before-the-ways-are-applied`: Trinisphere: does a Phyrexian symbol paid with 2 life still count as one mana? | close call, lean switch (no: Gitaxian Probe paid with life costs {3}) | low |
| 31 | `only-as-colorless-before-other-spend-permissions`: Celestial Dawn with Mycosynth Lattice: may your nonwhite mana pay a colored cost? | close call, lean switch (no) | low |
| 39 | `this-turn-delayed-triggers-end-with-until-end-of-turn-effects`: Graceful Reprieve: does "when it dies this turn" catch a death in the cleanup step? | close call, lean keep (no) | low |
| 40 | `modified-event-caused-only-by-a-resolving-spell-or-ability`: a Darksteel Colossus sacrificed as a cost is shuffled in: did "a spell or ability" cause the shuffle (Psychogenic Probe)? | close call, lean keep (no) | low |
| 41 | `top-card-conditions-read-an-unrevealed-card`: Vampire Nocturnus: does "the top card is black" read a top card not yet revealed? | close call, lean keep (yes) | low |
| 42 | `legend-rule-groups-shared-names-transitively`: legend rule, Spy Kit creature sharing a name with two others: keep one or two? | close call, lean switch (two) | low |
| 45 | `shuffle-instead-shuffled-by-the-owner`: a stolen Darksteel Colossus goes to its owner's library: who shuffles it in? | close call, lean switch (its controller) | low |
| 63 | `entering-counters-after-what-the-effect-says-it-is`: Xu-Ifit returns a creature that "has no abilities" while Tayam gives it a vigilance counter as it enters: does it have vigilance? | close call, lean keep (yes, the counter is later) | low |
| 64 | `dependency-loop-waits-as-a-whole`: Life and Limb and Blood Moon depend on each other, and Life and Limb also depends on a later Prismatic Omen: does the pair wait for the Omen? | close call, lean switch (no: the three apply in plain timestamp order) | low |
| 74 | `copy-exception-adding-a-color-copies-color-defining-abilities`: Ratadrabik's token is "black ... in addition to its other colors": does it still copy a color indicator (Rograkh) or devoid (Ulalek)? | close call, lean keep (both are copied) | low |
| 75 | `copy-of-a-trigger-never-put-on-the-stack`: Aboleth Spawn copying an enters ability whose controller lost the game before it went on the stack: is there anything to copy? | close call, lean keep (it is copied, with no modes or targets) | low |
| 85 | `battle-attackers-blockable-by-the-protectors-team`: in Two-Headed Giant, can the protector's teammate block a creature attacking a battle (Invasion of Azgol)? A Siege ruling and CR 805.10d conflict | close call, lean keep (yes, follow CR 805.10d and flag the ruling) | low |
| 99 | `once-only-delayed-trigger-waits-past-a-false-intervening-if`: a one-shot delayed ability has an "if", and its event happens while the "if" is false: is it used up, or does it wait for the next time? (no printed card shows it) | close call, lean switch (it's used up by the next occurrence of its event, whether or not the "if" is true) | low |

## Summary table (all rows)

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
| 53 | Rulings stopping signal: accept "exhausted" as done for the rulings criterion (C1)? | yes, with judge-audit-3 as the independent check | high |
| 54 | D3: the verified-card count | keep raising it, but no target as part of "done" | medium |
| 55 | D6: when to refresh the card data (the CR half is done) | first thing after you resume work | medium |
| 56 | The four deviations with no recorded review by you | accept all four | high |
| 57 | Charismatic Conqueror's endless loop against "0 failures" in the final sweep (C6) | excuse it as a registered known loop | high |
| 58 | Unpark roundtrip-probe-1 and property-tests-3? | yes, the probe first (its condition is met) | medium |
| 59 | Reword the mutation criterion (C5) to count only mutants that aren't equivalent? | yes | high |
| 60 | D2: review the ruling discrepancy log and report to Wizards | keep it for the end, as decided | high |
| 61 | The "Revisit later" list | no action now; revisit before "done" | high |
| 62 | `grand-melee-departed-turn-as-the-marker-passes`: in Grand Melee, a departed player's next turn "would have begun" as a turn marker passes their seat (or once another marker stops making them wait), not only when the marker's new holder starts? | keep | medium |
| 63 | `entering-counters-after-what-the-effect-says-it-is`: Xu-Ifit returns a creature that "has no abilities" while Tayam gives it a vigilance counter as it enters: does it have vigilance? | close call, lean keep (yes, the counter is later) | low |
| 64 | `dependency-loop-waits-as-a-whole`: Life and Limb and Blood Moon depend on each other, and Life and Limb also depends on a later Prismatic Omen: does the pair wait for the Omen? | close call, lean switch (no: the three apply in plain timestamp order) | low |
| 65 | `dependent-effect-waits-without-jumping-ahead`: once Prismatic Omen has applied, does Life and Limb jump ahead of an older, unrelated Lignify? | keep (no, timestamp order) | medium |
| 66 | `started-effect-continues-after-its-condition-stops`: "As long as you control a creature with power 4 or greater, this gets +1/+1 and has flying": if Diminish shrinks that creature, does the +1/+1 still apply? | keep (yes, an effect that started keeps going) | medium |
| 67 | `player-cant-be-attacked-at-declaration`: may a token that enters attacking (Militia's Pride) attack a player who "can't be attacked" (Island Sanctuary)? | keep (yes) | high |
| 68 | `block-requirements-once-a-cost-is-paid`: a creature pays Archangel of Tithes's tax to block; must it then block the creature with Lure? | keep (yes, if it pays it must obey) | high |
| 69 | `banding-assigner-may-trample-over`: a creature with banding blocks a trampler; may the defending player let the excess damage trample over? | keep (yes, their choice) | medium |
| 70 | `band-requirements-on-declared-pairs`: a flyer with Lure is banded with a ground creature; must ground creatures block the band? | keep (no) | medium |
| 71 | `banded-attackers-damage-counts-for-trample`: does damage the defending player assigns for one attacker (because of banding) count toward lethal damage for another attacker's trample? | keep (yes) | medium |
| 72 | `protector-replaced-while-the-battle-is-attacked`: a battle's protector stops being a legal one while the battle is attacked: is a new one chosen at once? | keep (yes) | high |
| 73 | `copy-exception-color-retained-from-earlier-copy-effects`: Vesuvan Doppelganger "doesn't copy that creature's color": if another copy effect already changed its color, does it keep that color or go back to its printed blue? | keep (the color it has just before this copy effect applies) | medium |
| 74 | `copy-exception-adding-a-color-copies-color-defining-abilities`: Ratadrabik's token is "black ... in addition to its other colors": does it still copy a color indicator (Rograkh) or devoid (Ulalek)? | close call, lean keep (both are copied) | low |
| 75 | `copy-of-a-trigger-never-put-on-the-stack`: Aboleth Spawn copying an enters ability whose controller lost the game before it went on the stack: is there anything to copy? | close call, lean keep (it is copied, with no modes or targets) | low |
| 76 | `together-choice-completed-by-the-player`: a player answers "two cards from a single graveyard" (Jötun Grunt) with cards from two graveyards: what happens? | keep (keep what fits, ask the player for the rest) | medium |
| 77 | `of-chosen-values-chosen-separately`: an ability that uses "the power of a creature you control" twice: one choice or two? (No printed card.) | keep (a separate choice each time) | medium |
| 78 | `x-announced-beyond-a-million-is-unpayable`: may a player announce X greater than 1,000,000 (Blaze, Toxic Deluge)? | keep (no: the spell or activation is taken back) | high |
| 79 | `if-you-dont-pay-as-unless-in-loops`: does "you may pay {2}. If you don't, ..." (Chaos Spewer) count as "... unless you pay {2}" when deciding whether a loop is a draw? | keep (yes) | high |
| 80 | `highest-life-total-tie-is-part-of-the-win`: does Celestial Convergence's "tied for highest life total, the game is a draw" wait for the last omen counter? | keep (yes) | high |
| 81 | `range-combat-conditions-combined`: with a limited range of influence, does "attacks or blocks", "attacks alone" or "attacks and isn't blocked" (Luminous Wake, Farrel's Mantle) trigger when the other side of the combat is out of range? | keep (yes, only the named creature must be in range) | high |
| 82 | `range-damage-received-events`: with a limited range of influence, does "whenever enchanted creature is dealt damage" (Binding Agony) trigger when the damage source is out of range? | keep (yes, only the damaged permanent must be in range) | medium |
| 83 | `range-player-damage-events`: with a limited range of influence, does "whenever [a player] is dealt damage" (Grievous Wound) trigger when the damage source is out of range? | switch (treat players like permanents: an out-of-range source doesn't stop the trigger) | medium |
| 84 | `each-player-shared-damage-counted-once`: if each player's part of one instruction damages the same creature, how much of that damage is "dealt this way" by each part? (no printed card) | keep (each part counts its own share, never the total several times) | medium |
| 85 | `battle-attackers-blockable-by-the-protectors-team`: in Two-Headed Giant, can the protector's teammate block a creature attacking a battle (Invasion of Azgol)? A Siege ruling and CR 805.10d conflict | close call, lean keep (yes, follow CR 805.10d and flag the ruling) | low |
| 86 | `losing-zero-life-is-no-event`: does losing or paying 0 life (Exsanguinate or Toxic Deluge with X = 0) trigger "whenever a player loses life" (Exquisite Blood)? | keep (no, nothing was lost) | high |
| 87 | `as-enters-choices-that-move-nothing-may-take-leaving-objects`: can Phylactery Lich put its counter on an artifact that is leaving the battlefield as the Lich enters? | keep (yes; only choices that move the chosen object are restricted) | medium |
| 88 | `first-draw-in-draw-step-is-a-card-drawn`: for Notion Thief, does a failed draw from an empty library use up "the first one they draw" in that draw step? | keep (no, only a card actually drawn counts) | medium |
| 89 | `zone-change-to-battlefield-as-it-would-exist`: does "would put a land onto the battlefield" (Land Equilibrium) see Valakut Awakening played as its land side, Valakut Stoneforge? | keep (yes: judge the card as it would exist on the battlefield) | high |
| 90 | `land-played-this-way-enters-tapped-is-ordered`: is Lightstall Inquisitor's "Each land played this way enters tapped" a replacement effect that the land's player orders with the land's own (Heart of Yavimaya)? | keep (yes, the player orders them) | medium |
| 91 | `dig-chosen-then-rest-separate-moves`: is "Put that card onto the battlefield and the rest into your graveyard" (Animal Magnetism, Underrealm Lich) one simultaneous move or two? | keep (two moves, the chosen card first) | high |
| 92 | `life-floor-counts-life-gained-in-the-same-damage-event`: does Worship count the life your lifelink creature gains you in the same combat damage? | keep (yes, it looks at the whole damage event) | high |
| 93 | `damage-life-loss-per-source`: two creatures damage a player at once: does Exquisite Blood trigger twice or once, for the total? | switch (one loss of life for each player, the total; Exquisite Blood triggers once) | medium |
| 94 | `prevented-this-way-once-per-instance`: Awe Strike stops a trampler's damage to a blocker and to you: do you gain life once or twice? | keep (once, for all the damage prevented) | medium |
| 95 | `together-targets-replaced-by-the-first-group`: a player picks targets that don't go together (Deadeye Tracker, cards from two graveyards): does the engine pick other targets, or ask again? | switch (keep the first targets chosen and ask the player to complete the group) | medium |
| 96 | `cost-reductions-in-the-cheapest-order`: may the engine order cost reductions for the player (Morophon with Aang), always the cheapest way? | keep (cheapest order, without asking) | medium |
| 97 | `x-of-colors-paid-with-the-first-color-first`: automatic payment for Soul Burn's X: black mana before red? | keep (black first) | high |
| 98 | `who-faces-a-dilemma`: who "faces a dilemma" for random modes, for modes an opponent chooses, and for copies (Seven of Nine)? | keep (whoever chooses the modes, at random included; nobody for a copy), but switch one part: a triggered ability removed after its modes were chosen still counts | high; medium for the switched part |
| 99 | `once-only-delayed-trigger-waits-past-a-false-intervening-if`: a one-shot delayed ability has an "if", and its event happens while the "if" is false: is it used up, or does it wait for the next time? (no printed card shows it) | close call, lean switch (it's used up by the next occurrence of its event, whether or not the "if" is true) | low |
| 100 | `lookback-intervening-if-sees-the-board-before`: every creature dies at once with Lifeline out: is its "if another creature is on the battlefield" checked against the board just before the deaths? | keep (yes: Lifeline triggers, and the "if" is checked again as it resolves) | high |
| 101 | `once-each-turn-caps-additional-triggers`: does Teysa Karlov make Vraan, Executioner Thane's "triggers only once each turn" ability trigger twice? | keep (no, it triggers once) | high |
| 102 | `cost-exiled-cards-include-the-source`: does the Vecna token also get The Book of Vile Darkness's own end-step Zombie ability? | keep (yes: "the exiled cards" are the Book, the Eye and the Hand) | high |
| 103 | `land-play-replaced-by-its-own-instead-is-played`: you play Lotus Vale and make the sacrifice, so its own "instead" puts it onto the battlefield: did you play a land (Horn of Greed, City of Traitors)? | keep (yes, you played it) | medium |
| 104 | `land-play-replaced-into-another-zone`: a land you play ends up in exile (Dryad Arbor with Containment Priest) or in the graveyard (Lotus Vale with no sacrifice): do "plays a land" abilities trigger? | switch (yes in both cases; now only the exiled land counts) | medium |
| 105 | `library-reorder-which-cards`: which revealed cards does an instruction such as a scry "reorder", making them new objects (Temporal Aperture's permission ends)? | keep (all of them if it places two or more; a single card only if it moved) | medium |
| 106 | `looked-at-library-cards-stay-the-same-objects`: do cards you only looked at (scry, Sage Owl) become new objects when you put them back, as revealed cards do? | keep (no; a known departure from the rule's letter with no visible effect) | medium |
| 107 | `meld-component-of-a-merged-permanent-is-on-the-battlefield`: Gemrazer mutates over Graf Rats, a meld card: can Ixidron turn the pile face down? | keep (no, whether the meld card is on top or not) | medium |
| 108 | `replacing-instructions-run-as-the-effect-applies`: Kalitas's "exile it and create a Zombie" happens at the same time as the other deaths? | confirm (yes) | high |
| 109 | `full-text-undefined-mana-cost`: Volrath's Shapeshifter over Dryad Arbor: keep its own mana cost (your Nov 5 decision), given a third reading you weren't shown? | confirm your decision | medium |
| 110 | `keyword-cost-instruction-casts-that-way`: a future "cast it for its evoke cost" card: does the spell count as evoked? | confirm (yes) | high |
| 111 | `life-totals-and-life-stakes-bounded`: cap life totals at about 2.1 billion? | confirm | high |
| 112 | `one-of-each-quality-may-repeat-an-object`: Noxious Vapors: may one white-blue card be both the white and the blue choice? | confirm (yes) | high |
| 113 | `put-onto-the-battlefield-flipped-any-card`: a Clone returned "flipped" by Homura's ability is flipped? | confirm (yes) | high |
| 114 | `destruction-replacements-before-zone-change-replacements`: regeneration comes before Kalitas's "would die", with no choice offered? | confirm (yes) | high |

## About the text below

- Every line that starts with ">" is a word-for-word quotation, checked by script (`scripts/check_brief_quotes.py`).
  Rulings are Scryfall's (data of 2026-09-24), with their dates. Rules are from the Comprehensive Rules (CR)
  effective 2026-11-06.
- Rulings published since that data was downloaded were searched too (Scryfall's data of 2026-12-22). Only
  Seven of Nine's bear on a row here (row 98).
- "The entry" is the reading's entry in the interpretation register (`docs/interpretations/`), which has the full
  rules, rulings, code and tests. "The independent reference" is a second implementation of part of the rules, written
  from the CR and rulings without seeing the engine.

**A few terms.**
- *Ruling*: an official note by Wizards of the Coast on how a card works, dated.
- *APNAP order*: the player whose turn it is acts first, then the others in turn order (CR 101.4).
- *Replacement effect*: an effect that changes an event as it happens ("instead"; CR 614).
- *State-based actions*: checks the game makes automatically, such as a creature with 0 toughness going to the
  graveyard (CR 704).
- *Delayed triggered ability*: an ability a spell or ability sets up to trigger later (CR 603.7).
- *Last known information*: what an object looked like just before it left its zone (CR 608.2h).
- *Range of influence*: a multiplayer option (Grand Melee, Emperor) where each player affects only players seated
  near them (CR 801).

## Part 1: provisional readings from before Dec 3 (rows 1–45)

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
field by the Dec 3 brief):

> Grumgully, the Generous (2019-10-04): "If a non-Human creature enters the battlefield as a copy of a Human creature, it won't get a +1/+1 counter. Similarly, if a Human enters as a non-Human creature, it will get a +1/+1 counter."
>
> Metallic Mimic (2017-02-09): "Even though Metallic Mimic is a Shapeshifter, other Shapeshifter creatures you control won't get a +1/+1 counter unless you chose Shapeshifter as Metallic Mimic entered the battlefield. If you do, that creature must be entering the battlefield as a Shapeshifter to get a +1/+1 counter. It won't get a +1/+1 counter if it enters the battlefield as a copy of a non-Shapeshifter creature."

The Master, Transcendent, the other "It's a ..." returner the entry names, on how its 611.2e
effect beats the creature's own abilities (also added by the Dec 3 brief):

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

(The second of those was missing from the entry; added by the Dec 3 brief.) The test's card with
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

(The last two were missing from the entry; added by the Dec 3 brief. Aegar's other four rulings are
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
from the entry (it said the cards' rulings "say nothing more about it"); added by the Dec 3 brief.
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

(The third was missing from the entry; added by the Dec 3 brief. Sorrow's Path's other four are about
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
the Dec 3 brief's. The compile-manual-combat item, whose review left both parts open, gives no leaning:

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
its Why; added by the Dec 3 brief, the cumulative upkeep one by its review. Promise of Loyalty's two others are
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

On 608.2f's own example (missing from the entry; added by the Dec 3 brief):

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

What changes between the two readings (missing from the entry; added by the Dec 3 brief):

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
again for the Dec 3 brief).

**Recommendation: switch. Confidence: medium.** Your own decision for combat triggers says the
event consists of what the trigger condition describes:

> Register range-combat-trigger-events, Decision: "Decided by the user, Oct 21: as in the example, only what the trigger condition names."

The review of register-sweep-2 noted that this reasoning points to the alternative here:

> docs/agents/reports/register-sweep-2.md: "`entering-event-includes-its-controller-for-range` (the user's reasoning for combat triggers, "the event consists of what the trigger condition describes", points to the alternative, as the entry says, but the user decided combat triggers only)"

The source is that report; the "switch" is the Dec 3 brief's, for consistency with your Oct 21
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
the Dec 3 brief. None speaks of a player who has left. The cards' other rulings are about other parts of the cards:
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

(Weathered Runestone's second was missing from the entry; added by the Dec 3 brief. The cards' other
rulings are about casting spells or playing lands from graveyards and libraries, and Yedora's about
turning the Forest face up.)

**Recommendation: keep. Confidence: medium.** The Cage's manifest ruling only works if the
face-down card is what's checked: manifesting a land card from a graveyard is impossible under the
Cage because the manifested card is "a 2/2 face-down creature card" by then. Source: the entry's
Why; registered by mutation-2's replacement.rs run.

The best argument against is new: the independent replacement-effects reference (written from the rules
without seeing the engine, Dec 11–12) read it the other way, from "Look at the card as it exists in your
graveyard", and Kunoros's Theros God sentence above also looks at the card in the graveyard.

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
the Dec 3 brief. The entry quotes all nine of Gather Specimens' rulings and all of Thief of Blood's and
Sin's; Crafty Cutpurse's other five are about tokens created attacking, abilities they gain and
several players' Cutpurses.)

**Recommendation: close call, lean switch. Confidence: low.** Gather Specimens' ruling has it apply
"before any other replacement effects", and the would-be controller makes the choices among the
effects that follow; once Gather Specimens has applied to each permanent, the player they are
entering under is P1. No rule or ruling speaks of ordering several permanents. The engine asks the
order before any effect applies because that is where its machinery asks it. Source: the Dec 3 brief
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
entry by the Dec 3 brief's review):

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
list), so it may be better fixed together with it. Source: the Dec 3 brief; register-sweep-3's review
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
rulings were missing from the entry; added by the Dec 3 brief. Drown in the Loch's words are on 14 other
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
> CR 724.5: "While controlling another player, a player makes all choices and decisions the controlled player is allowed to make or is told to make by the rules or by any objects."
>
> CR 734.1: "If a player takes an illegal action or starts to take an action but can’t legally complete it, the entire action is reversed and any payments already made are canceled."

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

(The last three were missing from the entry; added by the Dec 3 brief. Its seven others are about what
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

(All but Trinisphere's were missing from the entry; added by the Dec 3 brief. Gitaxian Probe's words are on
every Phyrexian-mana card of its set. Dismember's and Mental Misstep's are about mana value, not the
cost.)

**Recommendation: close call, lean switch. Confidence: low.** The way of paying is fixed before the
total cost is determined (601.2b, 118.13a, Gitaxian Probe's ruling), so when Trinisphere looks at
"the mana component of the spell's cost", a symbol announced as 2 life pays no mana. The review of
compile-manual-casting-costs implemented this switch and then took it back for you:

> Register minimum-total-cost-counts-symbols-before-the-ways-are-applied, Alternatives: "The review of compile-manual-casting-costs implemented this and took it back for the user: it changes a reading an audit test pins, and the engine would have to decide the ways it leaves to the automatic payment ("either way", the default answer) before the minimum applies."

For keeping: a Phyrexian symbol is a colored mana symbol of the cost (107.4f), the reading you took for
cost reductions on Nov 11 (`phyrexian-symbol-colored-reduction`). Source: the entry and that review;
the lean is the Dec 3 brief's.

The independent costs reference (Dec 11) also reads it as the alternative: {3} and 2 life. That adds
to the case for switching.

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
answer. Source: the lean is the Dec 3 brief's. The entry (the worker of register-sweep-3, accepted by its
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
> CR 726.2: "“Whenever a creature deals combat damage to the monarch, its controller becomes the monarch.”"
>
> CR 727.2: "“Whenever one or more creatures a player controls deal combat damage to the player who has the initiative, the controller of those creatures takes the initiative,”"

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
rulings in its Why; added by the Dec 3 brief, and Norn's Decree's dated.) The one expert answer found on
the web (work item web-research-1) draws the engine's line for ward against Frost Titan:

> docs/agents/research/web-answers-nov20.md: "Ward says "that player pays X", so the player who cast the spell targeting the creature will be the one who pays. However, Frost Titan says "its controller pays {2} [image]", which means that the spell's controller when the trigger resolves will have to pay."

**Recommendation: keep F, and mark it decided. Confidence: medium.** Research item ruling-research-2
put F at about 70% (investigator) and 60–65% (skeptic); web-research-1 recommends deciding it:

> docs/agents/research/web-answers-nov20.md: "decide F for the player-referring "that player" / "that opponent" / "they" whose antecedent is the trigger condition's "an opponent" (or "a player", "enchanted player"), with the object-based "its controller" read on resolution, as the engine does now."
>
> docs/agents/research/web-answers-nov20.md: "Keep the initiative as it is (fixed, matching the release notes' "the first player" and the designation card's "that player"), or leave that part provisional"

ruling-research-2 also asked you four sub-questions; the Dec 3 brief's suggested answers:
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

(The last three were missing from the entry; added by the Dec 3 brief, and the first one dated. Elesh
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

(Eon Hub's two were missing from the entry; added by the Dec 3 brief, and Paradox Haze's quote made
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

(Lagrella's second ruling's quote made word for word, and Oblivion Sower's added, by the Dec 3 brief: the
entry named Oblivion Sower as an effect that would wrongly trigger it too; that gap has been fixed since.
Oblivion Sower's other ruling is about face-down cards.)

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

(All but Psychic Battle's were missing from the entry; added by the Dec 3 brief. Psychic Battle's other two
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

(Golden Guardian's was missing from the entry; added by the Dec 3 brief. It leans to the alternative: "in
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

(Skill Borrower's was missing from the entry; added by the Dec 3 brief. The entry quotes every ruling of
Vampire Nocturnus, Crown of Convergence, Mul Daya Channelers, Future Sight and Fling.)

**Recommendation: close call, lean keep. Confidence: low.** 401.5 limits what players may see, not
what the card is; Snoop's ruling is about abilities taken from the card, which you extended only to
Skill Borrower. For switching: consistency with that decision. Source: register-sweep-2's review; the lean is
the Dec 3 brief's:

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
added by the Dec 3 brief. None speaks of names shared through a third permanent.)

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

(The last three were missing from the entry; added by the Dec 3 brief. The entry quotes every ruling of
Bludgeon Brawl, Mycosynth Lattice, Encroaching Mycosynth, Animate Dead, Replenish, Wild Growth,
Danitha, Darksteel Garrison and Dan Lewis's relevant ones.)

**Recommendation: keep. Confidence: low.** 303.4d resolves the nearest overlap (an Aura that's also a
creature) the same way: unattached, then to the graveyard. For (c), Danitha's two rulings apply the
Equipment rule only to a "non-Aura Equipment", as 301.5e does. Source: the entry; registered by
mutation-2's sba.rs run (its review added (c) and (d)).

The independent reference for state-based actions (Dec 11) reads (b) differently: an Equipment that is also an
Aura follows only the Aura rules, so Wild Growth on a Forest stays attached.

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
the Dec 3 brief. The entry quotes every ruling of the five self-shuffling cards and of the four shuffle
watchers; none names who shuffles.)

**Recommendation: close call, lean switch to (A). Confidence: low.** No rule says who performs a static
ability's modified event; by analogy, 608.2c and Green Sun's Zenith's ruling have the player who
carries out the instruction shuffle another player's library. The review of register-sweep-3 noted
that 109.5 supports (A):

> docs/agents/reports/register-sweep-3.md: "109.5's "you" of a static ability (its object's controller) supports (A), which the entry gives. Left provisional."

Source: the entry ("(A) ... is as reasonable") and that review; the lean is the Dec 3 brief's.

**Cards affected.** Darksteel Colossus, Blightsteel Colossus, Progenitus, Legacy Weapon and Nexus of Fate
put into a graveyard while another player controls them, with Cosi's Trickster or Psychic Surgery.

## Part 2: the other open questions (rows 46–61)

Each was re-checked on Dec 23. Rows 52–55, 57 and 58 say what has changed since Dec 3.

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
has no such rule and its own rulings. Source: the Dec 3 brief; the item files give none.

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
skeptic's question; the yes is the Dec 3 brief's.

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
> Register shuffle-into-owners-library-by-the-instructions-player, Why: "721.3d, Green Sun's Zenith's and Elixir of Immortality's rulings settle it for their wordings"

**Recommendation: yes, confirm all five; a worker then adds a "Decided by the worker of item ... ,
accepted by its review" line to each (no behavior changes). Confidence: high.** Each follows its card's
text (or, for the last, its rulings), and none was disputed by its review. Source: the Dec 3 brief
(register-sweep-3 left them for the next sweep and gives no leaning).

**Since Dec 3.** Each entry now carries its "Decided by the worker of item ..." line, so only your confirmation is
missing.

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

**Since Dec 3.** The Forge comparison you approved on Dec 10 has been run on the cards' compiled text (two passes; a
third phase, playing games side by side, was recommended against). Independent references written from the rules alone now
check layers, replacement effects, combat, state-based actions, costs, and targeting. They found more than 25 engine bugs that the rulings
hadn't, so C1 has the independent check it lacked. The recommendation stands and its confidence is now high.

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

**Since Dec 3.** On Dec 10 you agreed to raise the count. It has gone from 19,913 cards (62.0%) to 24,114 (75.1%). The
remaining question is only whether a target is part of "done". The recommendation stands: no target.

### 55. D6: when to refresh the data (now including a newer CR)

**Question.** You decided (Nov 10): no data refresh until the project is in a settled state. Since then
Wizards published a CR effective 2026-11-06 (a new rule 713, Meld Cards, so 713–733 become 714–734).
When should the data and the CR be refreshed?

> docs/agents/finish-line-plan.md: "**D6:** no data refresh until the project is in a settled state."
>
> docs/agents/research/web-answers-nov20.md: "The repository's CR is effective 2026-09-25; Wizards now publishes one effective 2026-11-06"
>
> docs/agents/research/web-answers-nov20.md: "The rules these questions use are unchanged in wording. **Recommendation:** a data-update item, outside this one (the register's and the tests' citations of 713–733 would move with it)."

**Recommendation on Dec 3: as decided, after the engine is settled (once `compile-manual-*` and the mutation
runs have landed), the Scryfall data and the new CR together, in one data-update item. Confidence:
high.** The renumbering touches many `cr!` citations, best done once. Source: your D6 and
web-research-1.

**Since Dec 3.** Half is done: the engine has used the CR effective 2026-11-06 since Dec 12. The card and rulings data is
still from Sept 24. The download works again (Dec 23), and Scryfall now has 721 more card names and about
2,000 more or reworded ruling texts, including a set with new mechanics that is legal in Standard (row 98).

**Recommendation now: yes, refresh the card data as the first item after you resume work. Confidence: medium.**
The hand-written cards and the mutation runs have landed, which is what the refresh was waiting for. One of the new
rulings already bears on a reading in the Dec 3 brief (row 98). It costs one session plus a few hours of card sweeps.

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
the Dec 3 brief (finish-line-review-1 names both options without a leaning).

**Since Dec 3.** The Dec 10 final sweep (65,350 games) had no failures except Charismatic Conqueror's own two slow games, so
this row is all that stands between C6 and "met".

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
6 and 8); the timing is the Dec 3 brief's.

**Since Dec 3.** The condition is met: every hand-written card is now compiled. The verified count also passed 75%, so the
round-trip probe is the more useful of the two. Both are still parked until you say otherwise.

### 59. Reword the mutation criterion (C5)

**Question.** C5 asks every core file to kill 90% of its sampled mutants. A file whose surviving
mutants are all "equivalent" (they change nothing a game can see) can't reach it.

> docs/agents/reports/finish-line-review-1.md: "As worded, the target can't be met by permissions.rs: its 41 equivalent survivors count as missed, which caps it at 81.9% (186 of 227), though every non-equivalent mutant is killed. Counting the kill rate over non-equivalent mutants would make the target reachable"

**Recommendation: yes, count the kill rate over mutants that aren't equivalent. Confidence: high.**
Every survivor is still classified, so nothing is hidden. Source: finish-line-review-1.

### 60. D2: the ruling discrepancy log and the report to Wizards

**Question.** The log (`docs/RULING_DISCREPANCIES.md`, about 80 entries, nearly all "open for review") lists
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
row 55). Confidence: high.** Rows 14 and 22 of the Dec 3 brief touch two of them (Ixidron's entering
effects; counter modifiers on an entering permanent).

## Part 3: a provisional reading from Dec 3 (row 62)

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
of the marker begins their turn. Their phased-out permanents phase in at the next untap
step after that, whichever marker's turn it is in (702.26n).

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

## Part 4: provisional readings since Dec 3 (rows 63–107)

### Characteristics and layers (rows 63–66)

#### 63. `entering-counters-after-what-the-effect-says-it-is`

**Question.** Xu-Ifit returns a creature card and says the creature "has no abilities". Tayam makes the
same creature enter with a vigilance counter. A keyword counter gives its keyword, and "has no abilities"
takes abilities away. Both start as the creature enters. Which is later, and so wins?

> Oracle, Xu-Ifit, Osteoharmonist: "{T}: Return target creature card from your graveyard to the battlefield. It's a Skeleton in addition to its other types and has no abilities. Activate only as a sorcery."
>
> Oracle, Tayam, Luminous Enigma: "Each other creature you control enters with an additional vigilance counter on it."

**The engine now.** The counter is later. The creature is a Skeleton with no abilities of its own, but it
has vigilance from the counter. (This follows from the engine's general order. No test covers this pair.)

**The alternative.** The returning effect is later than the counters. The creature still has the vigilance
counter on it, but the counter gives it nothing.

**Rules.**

> CR 611.2e: "If a resolving spell or ability both puts a nontoken permanent onto the battlefield and creates a continuous effect stating that the permanent “is [characteristic],” that it “has [characteristic],” or that it doesn’t have a particular characteristic, that continuous effect applies simultaneously with the permanent entering the battlefield."
>
> CR 613.7b: "A continuous effect generated by the resolution of a spell or ability receives a timestamp at the time it’s created."
>
> CR 613.7c: "Each counter receives a timestamp as it’s put on an object or player."
>
> CR 613.7n: "If a continuous effect generated by a static ability of an object and a continuous effect generated by a resolving spell or ability that applies to that object would receive a timestamp simultaneously, such as due to an effect that puts that object onto the battlefield and sets its characteristics (see rule 611.2e), the continuous effect from the object’s own static ability receives an earlier relative timestamp."

**Rulings.** The entry quotes none and says no printed cards raise the question. Xu-Ifit with Tayam does,
and Xu-Ifit has two rulings, which the entry lacks:

> Xu-Ifit, Osteoharmonist (2025-07-25): "If a permanent returned to the battlefield by Xu-Ifit’s ability has an ability that triggers “when” it enters, it will lose that ability before it can trigger. If it has an ability that causes it to enter tapped, it will lose that ability before it can apply. The same is also true of any other abilities that modify how it enters the battlefield, such as abilities that would cause it to enter with some number of counters, or apply “as” it enters, such as Famished Worldsire’s devour land ability."
>
> Xu-Ifit, Osteoharmonist (2025-07-25): "If a permanent returned to the battlefield with Xu-Ifit’s ability gains an ability after being returned to the battlefield this way, it will keep that ability."

The first is about the creature's own "enters with counters" ability, which never applies. Tayam's
counter comes from another permanent, so it is still put on. The second favours the counter only if the
counter counts as given "after being returned". A playtest card's ruling, also missing from the entry, says
how to compare a counter with an effect, but not what to do in a tie:

> Recycla-bird (2019-11-12): "A permanent with a keyword counter on it gains that keyword. To determine how this interacts with continuous effects, use the counter’s timestamp. The timestamp of a counter is the most recent time that any counter of that kind was put onto that permanent."

Tayam's three rulings are about its activated ability.

**Recommendation: close call, lean keep. Confidence: low.** No rule breaks this tie. The best reason to keep
the engine's order is consistency with row 1. There, Master Biomancer's change to how a
creature enters is applied on top of what the returning effect says the creature is, and Tayam's counter is
the same kind of change. A counter also needs a permanent to be put on (613.7c). The best argument against
is 613.7n: when the creature's own static ability ties with the returning effect, the returning effect is
later, and one could treat counters the same way. The entry's own reason, that the effect is created before
the permanent arrives, is weak, because 613.7n treats the two as simultaneous. If you switch row 1, switch
this one too.

**Cards affected.** Xu-Ifit, Osteoharmonist with Tayam, Luminous Enigma, or with anything else that makes
other creatures enter with keyword counters. Cards that supply their own counter, such as Ghost Vacuum and
Perennation, take no abilities away.

#### 64. `dependency-loop-waits-as-a-whole`

**Question.** Normally the older of two effects applies first (timestamp order). But an effect "depends on"
another if applying the other would change what it does or what it affects, and then it waits for the other.
Two effects that depend on each other form a loop, and a loop is applied in timestamp order. What if one
member of the loop also depends on a third effect outside it?

You control, in this order, Life and Limb, Blood Moon and Prismatic Omen, plus Tropical Island and Gavony
Township. An opponent controls a Saproling token. Life and Limb and Blood Moon form a loop: Blood Moon stops
Tropical Island being a Forest, and Life and Limb makes the Saproling a nonbasic land. Life and Limb also
depends on the Omen, which makes Gavony Township a Forest. What is Gavony Township?

> Oracle, Life and Limb: "All Forests and all Saprolings are 1/1 green Saproling creatures and Forest lands in addition to their other types. (They're affected by summoning sickness.)"
>
> Oracle, Blood Moon: "Nonbasic lands are Mountains."
>
> Oracle, Prismatic Omen: "Lands you control are every basic land type in addition to their other types."

**The engine now.** The whole loop waits for the Omen. The order is Omen, Life and Limb, Blood Moon. Gavony
Township is a 1/1 Saproling creature land whose only land type is Mountain.

**The alternatives.**
- Plain timestamp order: Life and Limb, Blood Moon, Omen. Life and Limb applies while the Township is not
  yet a Forest, so the Township isn't a creature. It ends as a land with every basic land type.
- Each member waits only for what it depends on itself: Blood Moon, Omen, Life and Limb. The Township is a
  1/1 creature land with every basic land type. This was the engine's older behavior. It applies the loop's
  two effects out of timestamp order, which the rule's last sentence forbids.

**Rules.**

> CR 613.8b: "An effect dependent on one or more other effects waits to apply until just after all of those effects have been applied. If multiple dependent effects would apply simultaneously in this way, they’re applied in timestamp order relative to each other. If several dependent effects form a dependency loop, then this rule is ignored and the effects in the dependency loop are applied in timestamp order."
>
> CR 613.8a: "An effect is said to “depend on” another if (a) it’s applied in the same layer (and, if applicable, sublayer) as the other effect; (b) applying the other would change the text or the existence of the first effect, what it applies to, or what it does to any of the things it applies to; and (c) neither effect is from a characteristic-defining ability or both effects are from characteristic-defining abilities."
>
> CR 613.8c: "After each effect is applied, the order of remaining effects is reevaluated and may change if an effect that has not yet been applied becomes dependent on or independent of one or more other effects that have not yet been applied."

**Rulings.** None of these cards has a ruling about a loop. These say what each effect does:

> Life and Limb (2021-03-19): "Each Forest and Saproling will have the card types creature and land, and the subtypes Forest and Saproling. Each subtype maintains its correlation to the proper type: Forest isn't a creature type and Saproling isn't a land type."
>
> Blood Moon (2020-08-07): "Nonbasic lands will lose any other land types and abilities they had. They will gain the land type Mountain and gain the ability "{T}: Add {R}.""
>
> Prismatic Omen (2008-05-01): "Each land you control will have the land types Plains, Island, Swamp, Mountain, and Forest. They’ll also have the mana ability of each basic land type (for example, Forests can tap to produce {G}). They’ll still have their other subtypes and abilities."
>
> Tropical Island (2008-10-01): "This has basic land types, but it isn't a basic land. Things that affect basic lands don't affect it. Things that affect basic land types do."

The nearest ruling on dependency, which the entry lacks, is about a simple dependency with no loop:

> Urborg, Tomb of Yawgmoth (2021-03-19): "If an effect such as that of Magus of the Moon causes Urborg to lose its abilities by setting it to a basic land type not in addition to its other types, it won't turn lands into Swamps, no matter in what order those effects started to apply."

Other rulings of these cards are about summoning sickness, enters abilities, mana abilities, names and
supertypes.

**Recommendation: close call, lean switch (to plain timestamp order). Confidence: low.** 613.8b says that
when there is a loop "this rule is ignored". "This rule" is the rule that makes effects wait. So the loop's
members shouldn't wait for anything, and timestamps decide. The engine also makes Blood Moon wait for the
Omen, although Blood Moon doesn't depend on the Omen, and no rule tells it to. The best argument for keeping
is that the sentence may be meant only to break the loop, not to cancel a real dependency on something
outside it. An independent second implementation of the layer rules in this project also chose the engine's
reading, but marked it debatable.

**Cards affected.** Very few boards: a loop (Life and Limb with Blood Moon, or Ashaya, Soul of the Wild with
Life and Limb) plus a third, newer land-type effect such as Prismatic Omen or Urborg, Tomb of Yawgmoth.

#### 65. `dependent-effect-waits-without-jumping-ahead`

**Question.** An effect that depends on another "waits to apply until just after" it. Does "just after" also
move it ahead of an older effect that has nothing to do with either?

On the battlefield, in this order: Dryad Arbor, Prismatic Omen, Lignify on the Arbor, a Plains, Life and
Limb. You control all the lands. Life and Limb depends on the Omen, which makes the Plains a Forest. Lignify
is older than Life and Limb and depends on neither. Is the Arbor a Treefolk Saproling or only a Treefolk?

> Oracle, Lignify: "Enchant creature / Enchanted creature is a Treefolk with base power and toughness 0/4 and loses all abilities."
>
> Oracle, Life and Limb: "All Forests and all Saprolings are 1/1 green Saproling creatures and Forest lands in addition to their other types. (They're affected by summoning sickness.)"
>
> Oracle, Prismatic Omen: "Lands you control are every basic land type in addition to their other types."

**The engine now.** Omen, Lignify, Life and Limb: at each step, the oldest effect that isn't waiting for
anything applies. Lignify makes the Arbor a Treefolk, then Life and Limb adds Saproling. The Arbor is a
Treefolk Saproling.

**The alternative.** "Just after" means "immediately after": Omen, Life and Limb, Lignify. Lignify then
overwrites Saproling, and the Arbor is only a Treefolk.

**Rules.**

> CR 613.7: "Within a layer or sublayer, determining which order effects are applied in is usually done using a timestamp system. An effect with an earlier timestamp is applied before an effect with a later timestamp."
>
> CR 613.8b: "An effect dependent on one or more other effects waits to apply until just after all of those effects have been applied. If multiple dependent effects would apply simultaneously in this way, they’re applied in timestamp order relative to each other. If several dependent effects form a dependency loop, then this rule is ignored and the effects in the dependency loop are applied in timestamp order."
>
> CR 613.8c: "After each effect is applied, the order of remaining effects is reevaluated and may change if an effect that has not yet been applied becomes dependent on or independent of one or more other effects that have not yet been applied."

**Rulings.** None mentions dependency. Lignify's rulings fit the engine's result, if "after Lignify enters"
is taken to mean a later timestamp. The entry lacks the second one, which says the same of power and toughness:

> Lignify (2007-10-01): "Lignify overwrites previous effects that changed the enchanted creature's creature types. Any such effects that apply after Lignify enters will work normally."
>
> Lignify (2009-10-01): "Lignify will overwrite any previous effects that set the enchanted creature's power or toughness (such as Serendib Sorcerer does). Any such effects that apply after Lignify entered will work normally."

These say what the other effects do:

> Dryad Arbor (2011-09-22): "If Dryad Arbor is changed into another basic land type (such as by Sea's Claim), it continues to be a creature and a Dryad."
>
> Prismatic Omen (2008-05-01): "Each land you control will have the land types Plains, Island, Swamp, Mountain, and Forest. They’ll also have the mana ability of each basic land type (for example, Forests can tap to produce {G}). They’ll still have their other subtypes and abilities."
>
> Life and Limb (2021-03-19): "Each Forest and Saproling will have the card types creature and land, and the subtypes Forest and Saproling. Each subtype maintains its correlation to the proper type: Forest isn't a creature type and Saproling isn't a land type."

Other rulings of these cards are about color, playing Dryad Arbor as a land, summoning sickness, the
kindred card type, and what else Lignify overwrites.

**Recommendation: keep. Confidence: medium.** 613.8b makes a dependent effect *wait*. It delays an effect
that would otherwise apply too early. Here Life and Limb is the newest effect, so timestamp order already
puts it after the Omen, and it has nothing to wait for. Nothing in the rule moves an effect forward. When an
effect really is held back, it is older than the effect it waited for, so the engine does apply it
right after, ahead of the newer effects. "Just after" is honored where it matters. The best argument against
is the plain sense of "just after", together with 613.8: a dependency "will override the timestamp system".

**Cards affected.** Rare: three or more effects in one layer, where a newer effect depends on an older one
and clashes with an unrelated effect whose age is in between.

#### 66. `started-effect-continues-after-its-condition-stops`

**Question.** The game works out what a creature looks like in layers: abilities (layer 6), then set power
and toughness (7b), then bonuses (7c). One "as long as" ability can have parts in two layers. What if its
condition is true for the first part and false by the second?

No printed card has this form, so take a made-up 2/2: "As long as you control a creature with power 4 or
greater, this creature gets +1/+1 and has flying." Your only big creature is a 6/4 Craw Wurm, and Diminish
has made it 1/1. In layer 6 the Wurm still has power 6. In layer 7b it becomes 1/1. The +1/+1 comes after
that.

> Oracle, Diminish: "Target creature has base power and toughness 1/1 until end of turn."

**The engine now.** The effect started in layer 6, so it continues. The creature is a 3/3 with flying.

**The alternative.** Check the condition again in each layer. The creature has flying, but it is only 2/2.

**Rules.**

> CR 613.6: "If an effect should be applied in different layers and/or sublayers, the parts of the effect each apply in their appropriate ones. If an effect starts to apply in one layer and/or sublayer, it will continue to be applied to the same set of objects in each other applicable layer and/or sublayer, even if the ability generating the effect is removed during this process."
>
> CR 611.3a: "A continuous effect generated by a static ability isn’t “locked in”; it applies at any given moment to whatever its text indicates."
>
> CR 604.2: "Static abilities create continuous effects, some of which are prevention effects or replacement effects. These effects are active as long as the permanent with the ability remains on the battlefield and has the ability, or as long as the object with the ability remains in the appropriate zone, as described in rule 113.6."

**Rulings.** None covers a condition that changes partway through the layers. The closest is about an ability
that is removed partway through:

> Opalescence (2009-10-01): "The type-changing effect applies at layer 4, but the rest happens in the applicable layers. The rest of it will apply even if the permanent loses its ability before it's finished applying."

Humility has the same ruling. One ruling the entry lacks shows how conditions work over time. It is about the
game state changing, not about one pass through the layers:

> Jace's Phantasm (2017-11-17): "The last ability of Jace's Phantasm constantly monitors each opponent's graveyard to see if the bonus applies. If the stated condition becomes no longer true, the bonus immediately stops applying."

Diminish's two rulings say only which effects it overwrites and that bonuses and counters still apply.

**Recommendation: keep. Confidence: medium.** The main clause of 613.6 has no exception: if an effect "starts
to apply" in one layer, "it will continue to be applied" in the others. Losing the whole ability doesn't stop
it, so it would be odd if losing the condition did. The best argument against is that 613.6 names only the
removal of the ability, while 611.3a says a static ability's effect applies "at any given moment to whatever
its text indicates". Under both readings the creature flies because of a Wurm that ends up with power 1.
The engine's answer at least treats the two halves of the sentence alike.

**Cards affected.** None that I found. I searched the Oracle texts for "as long as" conditions that look at
power, toughness or an ability. Each one either has effects in a single layer or changes only what a player
or creature may do, such as Manor Gargoyle and Drowsing Tyrannodon.

### Combat (rows 67–72)

#### 67. `player-cant-be-attacked-at-declaration`

**Question.** Island Sanctuary says "you can't be attacked except by creatures with flying and/or islandwalk".
An opponent attacks your planeswalker, and Militia's Pride creates a Kithkin token that is "tapped and
attacking". May the token be attacking you?

> Oracle, Island Sanctuary: "If you would draw a card during your draw step, instead you may skip that draw. If you do, until your next turn, you can't be attacked except by creatures with flying and/or islandwalk."
>
> Oracle, Militia's Pride: "Whenever a nontoken creature you control attacks, you may pay {W}. If you do, create a 1/1 white Kithkin Soldier creature token that's tapped and attacking."
>
> Oracle, Personal Decoy: "You can't be attacked."

**The engine now.** Yes. "You can't be attacked" limits only which attacks can be declared. The token was
never declared as an attacker.

**The alternative.** The player can't be attacked at all, so the token would have to attack something else.
The engine treats The Aetherspark that way: a planeswalker that "can't be attacked" can't be chosen for a
creature that enters attacking.

**Rules.**

> CR 508.1c: "The active player checks each creature they control to see whether it’s affected by any restrictions (effects that say a creature can’t attack, or that it can’t attack unless some condition is met). If any restrictions are being disobeyed, the declaration of attackers is illegal."
>
> CR 508.4c: "A creature that’s put onto the battlefield attacking or that is stated to be attacking isn’t affected by requirements or restrictions that apply to the declaration of attackers."
>
> CR 508.4: "If a creature is put onto the battlefield attacking, its controller chooses which defending player, planeswalker a defending player controls, or battle a defending player protects it’s attacking as it enters the battlefield (unless the effect that put it onto the battlefield specifies what it’s attacking)."

**Rulings.** The entry missed the best ones. They say that effects which protect one player from attack don't
stop a creature from becoming an attacker in another way:

> Tahngarth, First Mate (2019-08-23): "Any effects that say that Tahngarth can't attack or can't attack a certain player (such as that of Propaganda, or if Tahngarth gains defender) affect only the declaration of attackers. They won't stop Tahngarth from becoming an attacking creature through its triggered ability."
>
> Winota, Joiner of Forces (2020-04-17): "Any effects that say that the Human can’t attack (such as that of Propaganda, or if you get a Human with defender) affect only the declaration of attackers. They won’t stop the Human you find from entering the battlefield attacking."
>
> Kaalia of the Vast (2020-08-07): "Any effects that say that the Angel, Demon, or Dragon creature can't attack (such as that of Propaganda or if the creature has defender) affect only the declaration of attackers. They won't stop the creature from entering the battlefield attacking."

Nine other cards say the same, among them Interplanar Brushwagg (also "can't attack a certain player"),
Alesha, Who Smiles at Death and Geist of Saint Traft. Changing what a creature attacks follows the same idea:

> Portal Mage (2017-08-25): "Reselecting which player or planeswalker a creature is attacking ignores all requirements, restrictions, and costs associated with attacking."

The rulings the entry does quote:

> Militia's Pride (2007-10-01): "The token enters attacking. It doesn't trigger "when a creature attacks" triggers and is not subject to restrictions on declaring attackers."
>
> Militia's Pride (2007-10-01): "You choose which player or planeswalker the token is attacking. It doesn't have to attack the same player or planeswalker as the creature that caused the ability to trigger."
>
> Gemini Engine (2004-12-01): "The Twin token enters as an untapped attacking creature. It's not subject to any costs to attack or restrictions on attacking."
>
> Personal Decoy (2019-11-12): "Creatures can still attack Personal Decoy, even though they can’t attack you."
>
> Territorial Hellkite (2017-08-25): "If a player can't be attacked, that player can still be chosen at random."
>
> Territorial Hellkite (2017-08-25): "If Territorial Hellkite can't attack the chosen player, it's free to attack any other player or planeswalker or to not attack. If there's a cost associated with attacking the chosen player, it's free to attack any other player or planeswalker or to not attack. But if there's a cost associated with Territorial Hellkite attacking at all, Territorial Hellkite has to attack the chosen player or not attack."
>
> The Aetherspark (2025-02-07): "If an effect causes The Aetherspark to become attached to a creature while it is being attacked, it will continue to be attacked."
>
> Blazing Archon (2014-02-01): "Unless some effect explicitly says otherwise, a creature that can’t attack you can still attack a planeswalker you control."

Other rulings: Island Sanctuary's three are about skipping draws and about the effect outlasting the card.
Personal Decoy's other two are about not being legendary and about its loyalty.

**Recommendation: keep. Confidence: high.** Propaganda protects a player, and the rulings say it affects
"only the declaration of attackers". Personal Decoy's own ruling rewords "You can't be attacked" as "they
can't attack you", which is the kind of restriction 508.1c describes, and 508.4c then exempts the token. The
best argument against is that the sentence speaks about the player, not the creatures, so it could be a
stronger ban. No ruling names a player who "can't be attacked" together with a creature that enters
attacking. If you keep this, The Aetherspark's different treatment deserves a second look.

**Cards affected.** Island Sanctuary. Personal Decoy is a playtest card that the project doesn't support yet.

#### 68. `block-requirements-once-a-cost-is-paid`

**Question.** Nobody has to pay a cost to block. But suppose you do pay. An opponent attacks with Archangel of
Tithes, a creature enchanted with Lure, and a third creature. You pay {1} so that your Grizzly Bears can
block. Must the Bears block the creature with Lure, or may they block the third creature?

> Oracle, Archangel of Tithes: "As long as this creature is attacking, creatures can't block unless their controller pays {1} for each of those creatures."
>
> Oracle, Lure: "Enchant creature / All creatures able to block enchanted creature do so."
>
> Oracle, War Cadence: "{X}{R}: This turn, creatures can't block unless their controller pays {X} for each blocking creature they control."

**The engine now.** The Bears must block the creature with Lure. You may decline to pay, and then they don't
block. A cost that applies only to blocking one particular attacker is different: you may refuse it and
block another attacker for free.

**The alternative.** Paying frees the creature from its requirements, so the Bears may block any attacker.
The engine worked this way until December 11.

**Rules.**

> CR 509.1c: "The defending player checks each creature they control to see whether it’s affected by any requirements (effects that say a creature must block, or that it must block if some condition is met). If the number of requirements that are being obeyed is fewer than the maximum possible number of requirements that could be obeyed without disobeying any restrictions, the declaration of blockers is illegal. If a creature can’t block unless a player pays a cost, that player is not required to pay that cost, even if blocking with that creature would increase the number of requirements being obeyed."
>
> CR 509.1d: "If any of the chosen creatures require paying costs to block, the defending player determines the total cost to block."

**Rulings.** The entry missed a set of rulings that name War Cadence and excuse only creatures whose cost is
*unpaid* (Turntimber Basilisk, Grappling Hook, Feral Contest and Tangle Angler have nearly the same words):

> Giant Ambush Beetle (2009-05-01): "Tapped creatures, creatures that can't block as the result of an effect, creatures with unpaid costs to block (such as those from War Cadence), and creatures that aren't controlled by the defending player are exempt from effects that would require them to block. Such creatures can be targeted by Giant Ambush Beetle's ability, but the requirement to block does nothing."

The rulings on the same question for attacks draw exactly the engine's line. The entry mentions the first
without quoting it:

> Furygale Flocking (2026-03-20): "If one of the tokens can't attack the appropriate player, its controller is free to have it attack any other player, planeswalker, or battle or to not attack with it. If there's a cost associated with attacking the appropriate player, its controller is free to have it attack any other player, planeswalker, or battle or not attack with it. However, if there's a cost associated with that token attacking at all, that token has to attack the appropriate player or not attack."
>
> Territorial Hellkite (2017-08-25): "If Territorial Hellkite can't attack the chosen player, it's free to attack any other player or planeswalker or to not attack. If there's a cost associated with attacking the chosen player, it's free to attack any other player or planeswalker or to not attack. But if there's a cost associated with Territorial Hellkite attacking at all, Territorial Hellkite has to attack the chosen player or not attack."

The rulings the entry quotes, on blocks:

> Lure (2017-11-17): "As blockers are declared, any creature that’s tapped or affected by a spell or ability that says it can’t block doesn’t block. If there’s a cost associated with having the creature block, no player is forced to pay that cost, so it doesn’t block if that cost isn’t paid."
>
> Breaker of Armies (2015-08-25): "If, during its controller’s declare blockers step, a creature the defending player controls is tapped or is affected by a spell or ability that says it can’t block, then it doesn’t block. If there’s a cost associated with having it block, its controller isn’t forced to pay that cost. If they don’t, the creature doesn’t have to block."
>
> Breaker of Armies (2015-08-25): "If a creature can’t legally block Breaker of Armies but could block another attacking creature, it may do so. Likewise, if a creature the defending player controls can’t block Breaker of Armies unless its controller pays a cost, its controller may decline to pay that cost and block a different attacking creature."
>
> Nessian Boar (2020-01-24): "If a creature can’t block Nessian Boar for any reason (such as being tapped), then it doesn’t block. If there’s a cost associated with having it block, the player isn’t forced to pay that cost, so it doesn’t have to block in that case either. If there’s a cost associated with having it block Nessian Boar, but not to block other attacking creatures, that creature is free to block one of those other creatures or to not block at all."
>
> Roar of Challenge (2014-09-20): "If, during the declare blockers step, a creature is tapped or is affected by a spell or ability that says it can’t block, then it doesn’t block. If there’s a cost associated with having that creature block, its controller isn’t forced to pay that cost. If the player doesn’t, the creature doesn’t block in that case either."
>
> Avalanche Tusker (2014-09-20): "If, during the declare blockers step, the target creature is tapped or is affected by a spell or ability that says it can’t block, then it doesn’t block. If there’s a cost associated with having that creature block, its controller isn’t forced to pay that cost. If the player doesn’t, the creature doesn’t block in that case either."
>
> Avalanche Tusker (2014-09-20): "If the target creature can’t block Avalanche Tusker, but could block another attacking creature, it’s free to block that creature or block no creatures at all."
>
> Qal Sisma Behemoth (2015-02-25): "If an effect says that Qal Sisma Behemoth must attack or block if able, you can choose not to pay the associated cost and ignore that requirement. Players are never forced to pay a cost to attack or block."
>
> Archangel of Tithes (2015-06-22): "If you control an untapped Archangel of Tithes, your opponents can choose to not attack with a creature that must attack if able. The same is true with respect to an attacking Archangel of Tithes and a creature that must block if able."
>
> Mark for Death (2013-01-24): "If there are any costs required for that creature to block (such as the one imposed by War Cadence), the creature’s controller isn’t required to pay those costs. In that case, the requirement to block would do nothing."
>
> Gaea's Protector (2018-04-27): "If each creature the defending player controls can’t block for any reason (such as being tapped), then Gaea’s Protector isn’t blocked. If there’s a cost associated with blocking Gaea’s Protector, the defending player isn’t forced to pay that cost, so it doesn’t have to be blocked in that case either."
>
> Monstrous Step (2020-04-17): "If the second target creature can’t block the first target creature for any reason (such as being tapped), then it doesn’t block. If there’s a cost associated with having it block the creature, the player isn’t forced to pay that cost, so it doesn’t have to block in that case either. That creature is free to block another creature or to not block at all."

(Treeshaker Chimera's ruling has the same words as Nessian Boar's.)

**Recommendation: keep. Confidence: high.** The rule protects you from having to pay. It doesn't excuse a
creature once you have paid. The rulings say the same: the creature doesn't block "if that cost isn't paid",
and only "creatures with unpaid costs" are exempt. On November 5 you decided the matching question for
attacks this way, on Furygale Flocking's ruling. The best argument against is Monstrous Step, which says the
creature "is free to block another creature" without separating a cost to block at all from a cost to block
that one attacker. Nessian Boar's ruling, three months older, does separate them.

**Cards affected.** "Must block" effects (Lure, Gaea's Protector, provoke) together with a cost to block at
all (an attacking Archangel of Tithes, War Cadence, Qal Sisma Behemoth).

#### 69. `banding-assigner-may-trample-over`

**Question.** Colossal Dreadmaw (6/6 trample) attacks you and Benalish Hero (1/1 banding) blocks it. Because
of banding, you assign the Dreadmaw's damage instead of its controller. You may put all 6 on the Hero. May
you instead put 1 on the Hero and let 5 trample over to yourself?

> Oracle, Benalish Hero: "Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)"
>
> Oracle, Colossal Dreadmaw: "Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)"

**The engine now.** You may. Unless you choose otherwise, all the damage stays on the blockers.

**The alternative.** All of the damage must go to the blockers. You would never be offered the chance to let
damage through to yourself, or to the planeswalker or battle being attacked.

**Rules.**

> CR 702.22j: "During the combat damage step, if an attacking creature is being blocked by a creature with banding, or by both a [quality] creature with “bands with other [quality]” and another [quality] creature, the defending player (rather than the active player) chooses how the attacking creature’s damage is assigned. That player can divide that creature’s combat damage as they choose among any creatures blocking it. This is an exception to the procedure described in rule 510.1c."
>
> CR 702.19b: "The controller of an attacking creature with trample first assigns damage to the creature(s) blocking it. Once all those blocking creatures are assigned lethal damage, any excess damage is assigned as its controller chooses among those blocking creatures and the player, planeswalker, or battle the creature is attacking."
>
> CR 510.1c: "A blocked creature assigns its combat damage to the creatures blocking it. If no creatures are currently blocking it (if, for example, they were destroyed or removed from combat), it assigns no combat damage."

**Rulings.**

> Benalish Hero (2009-10-01): "If a creature in combat has banding, its controller assigns damage for creatures blocking or blocked by it."
>
> Thorn Elemental (2018-04-27): "If blocked by a creature with banding, the defending player decides whether or not the damage is assigned “as though it weren’t blocked”."
>
> Defensive Formation (2004-10-04): "Damage assignment choices from Trample and other things which allow alternative damage assignments for attacking creatures are all made by you."

Chatzuk, Mighty Guitarist repeats the first one in 2024, after the damage assignment order was removed from
the rules. Defensive Formation, like banding, hands the choice to the defending player:

> Oracle, Defensive Formation: "Rather than the attacking player, you assign the combat damage of each creature attacking you. You can divide that creature's combat damage as you choose among any of the creatures blocking it."

No ruling mentions banding and trample together. Benalish Hero's other rulings are about forming bands. Thorn
Elemental's others are about protection and about not splitting its damage. The entry also quotes the
rules of 2003 to 2009, under which the player with the banding creature simply chose "how combat damage is
assigned".

**Recommendation: keep. Confidence: medium.** Thorn Elemental's ruling is very close: under banding, the
defending player also takes over the attacker's option to send its damage past the blockers. Defensive
Formation's ruling says the same and names trample. 702.22j calls itself an exception to 510.1c, not to the
trample rule. The best argument against is its wording, "among any creatures blocking it", which the reminder
text repeats and which leaves out the player. The choice seldom matters, since few players want the damage.

**Cards affected.** Any attacker with trample blocked by a creature with banding (Benalish Hero, Mesa
Pegasus, Banding Sliver) or by a "bands with other" group.

#### 70. `band-requirements-on-declared-pairs`

**Question.** Serra Angel, enchanted with Lure, attacks in a band with Benalish Hero. Your Grizzly Bears can't
block the flying Angel. But if they block the Hero, they end up blocking the whole band, the Angel included.
Are the Bears "able to block" the Angel, so that Lure forces them to block the Hero?

> Oracle, Lure: "Enchant creature / All creatures able to block enchanted creature do so."
>
> Oracle, Benalish Hero: "Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)"
>
> Oracle, Serra Angel: "Flying"

**The engine now.** No. The Bears can't be declared as a blocker for the Angel, so Lure asks nothing of them.
In the same way, blocking the Hero doesn't satisfy a "must be blocked if able" on the Angel.

**The alternative.** Count the blocks that banding adds. The Bears can block the Angel by way of the Hero, so
Lure makes them block the Hero, and that block satisfies requirements about the Angel.

**Rules.**

> CR 509.1a: "The defending player chooses which creatures they control, if any, will block. The chosen creatures must be untapped and they can’t also be battles. For each of the chosen creatures, the defending player chooses one creature for it to block that’s attacking that player, a planeswalker they control, or a battle they protect."
>
> CR 509.1c: "The defending player checks each creature they control to see whether it’s affected by any requirements (effects that say a creature must block, or that it must block if some condition is met). If the number of requirements that are being obeyed is fewer than the maximum possible number of requirements that could be obeyed without disobeying any restrictions, the declaration of blockers is illegal."
>
> CR 509.1h: "An attacking creature with one or more creatures declared as blockers for it becomes a blocked creature; one with no creatures declared as blockers for it becomes an unblocked creature."
>
> CR 702.22h: "If an attacking creature becomes blocked by a creature, each other creature in the same band as the attacking creature becomes blocked by that same blocking creature."

**Rulings.**

> Lure (2017-11-17): "Lure doesn’t give any creatures the ability to block the target creature. It just forces those creatures that are already able to block the creature to do so."
>
> Banding Sliver (2019-11-12): "Creatures don’t “share” abilities in a band. For example, if Banding Sliver bands with a creature with flying, Banding Sliver can be blocked by a creature without flying, and this causes the blocking creature to also block the creature with flying."
>
> Benalish Hero (2008-10-01): "If a creature with banding attacks, it can team up with any number of other attacking creatures with banding (and up to one nonbanding creature) and attack as a unit called a "band." The band can be blocked by any creature that could block a single creature in the band. Blocking any creature in a band blocks the entire band. If a creature with banding is blocked, the attacking player chooses how the blockers' damage is assigned."

The entry lacks this ruling on a card that requires a creature to block it. It shows that a creature stopped
by flying isn't "able to block" (Turntimber Basilisk's, Grappling Hook's and Feral Contest's say the same):

> Giant Ambush Beetle (2009-05-01): "If you choose to have the targeted creature block but that creature isn't able to block Giant Ambush Beetle (for example, because the targeted creature can block only creatures with flying), the requirement to block does nothing. The targeted creature is free to block whichever creature its controller chooses, or block no creatures at all."

There also seems to have been an official answer. A web search result quoted an old Lure ruling, dated
2004-10-04 on AetherHub, saying that if a Lured creature is in a band, only blockers able to block the Lured
creature are affected by the Lure. Our data doesn't have it: Lure's two rulings are now both from 2017. That
page and archived Gatherer pages couldn't be opened from here to check the exact words, so treat it as a strong
hint, not as proof.

**Recommendation: keep. Confidence: medium.** Blocks are declared one creature at a time (509.1a), and
requirements are checked on that declaration. Only afterwards does the block spread through the band
(702.22h). Lure forces only creatures "already able to block the creature". The old ruling, if quoted
correctly, settles the main case the engine's way. The best argument against is Benalish Hero's ruling:
"Blocking any creature in a band blocks the entire band."

**Cards affected.** Attacking bands that include a creature with Lure or "must be blocked if able" and an
ability such as flying that some blockers can't get past.

#### 71. `banded-attackers-damage-counts-for-trample`

**Question.** You attack with Colossal Dreadmaw (6/6 trample) and Typhoid Rats (1/1 deathtouch). Palace Guard
(1/4) blocks both. Benalish Hero also blocks the Rats, so because of banding the defending player assigns the
Rats' damage, and puts it on Palace Guard. That 1 deathtouch damage is lethal. May the Dreadmaw count it and
assign all 6 damage to the player?

> Oracle, Palace Guard: "This creature can block any number of creatures."
>
> Oracle, Typhoid Rats: "Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)"
>
> Oracle, Colossal Dreadmaw: "Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)"
>
> Oracle, Benalish Hero: "Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)"

**The engine now.** Yes, 6 damage can trample over. The defending player assigns the Rats' damage first, then
you assign the Dreadmaw's. (The defending player can avoid this by putting the Rats' damage on the Hero.)

**The alternative.** You announce first, and the defending player assigns the Rats' damage afterwards with
their own creatures' damage. You can't count on it: the Dreadmaw must assign 4 to Palace Guard, and at most 2
tramples over.

**Rules.**

> CR 702.19b: "When checking for assigned lethal damage, take into account damage already marked on the creature and damage from other creatures that’s being assigned during the same combat damage step, but not any abilities or effects that might change the amount of damage that’s actually dealt."
>
> CR 702.22j: "During the combat damage step, if an attacking creature is being blocked by a creature with banding, or by both a [quality] creature with “bands with other [quality]” and another [quality] creature, the defending player (rather than the active player) chooses how the attacking creature’s damage is assigned. That player can divide that creature’s combat damage as they choose among any creatures blocking it. This is an exception to the procedure described in rule 510.1c."
>
> CR 510.1: "First, the active player announces how each attacking creature assigns its combat damage, then the defending player announces how each blocking creature assigns its combat damage."
>
> CR 510.1e: "Once a player has assigned combat damage from each attacking or blocking creature they control, the total damage assignment (not solely the damage assignment of any individual attacking or blocking creature) is checked to see if it complies with the above rules."
>
> CR 805.10f: "As the combat damage step begins, the active team announces how each attacking creature will assign its combat damage. Then the defending team announces how each blocking creature will assign its combat damage. See rule 510.1."
>
> CR 101.4: "If multiple players would make choices and/or take actions at the same time, the active player (the player whose turn it is) makes any choices required, then the next player in turn order (usually the player seated to the active player’s left) makes any choices required, followed by the remaining nonactive players in turn order. Then the actions happen simultaneously."

**Rulings.** None is about the order of the two players' choices. These bear on who chooses and what counts.
The entry lacks Thrasta's, which is about the same check for planeswalkers:

> Benalish Hero (2009-10-01): "If a creature in combat has banding, its controller assigns damage for creatures blocking or blocked by it."
>
> Thrasta, Tempest's Roar (2021-06-18): "Trample over planeswalkers takes into account any other damage being assigned to the planeswalker at the same time. For example, if Thrasta and a 2/2 Bear Cub are attacking a planeswalker with seven loyalty counters on it (and are unblocked), Thrasta can assign 5 damage to the defending planeswalker and 2 damage to the defending player."
>
> Defensive Formation (2004-10-04): "Damage assignment choices from Trample and other things which allow alternative damage assignments for attacking creatures are all made by you."

(Camel's ruling has the same words as Benalish Hero's.) Other rulings quoted in the entry are about forming
bands, Deserts, Rhonas the Indomitable's attack condition and Great Fierce Bee's trigger. One of Banding
Sliver's describes the damage assignment order, which no longer exists.

**Recommendation: keep. Confidence: medium.** 702.19b counts "damage from other creatures that's being
assigned during the same combat damage step" and doesn't care who assigns it. 702.22j changes only who
chooses for an attacking creature, and 510.1 puts attacking creatures' damage in the first announcement.
510.1e also groups damage by who *controls* the creatures, so your total isn't checked until the Rats' damage
is assigned. The best argument against is 101.4, which the entry doesn't cite: when two players choose at the
same time, the active player goes first, so you would choose for the Dreadmaw before knowing where the Rats'
damage goes.

**Cards affected.** A trampler sharing a blocker with another attacker that a banding creature also blocks.
It needs a creature that can block several attackers, such as Palace Guard. Defensive Formation raises the
same question.

#### 72. `protector-replaced-while-the-battle-is-attacked`

**Question.** Every battle has a protector. A Siege's protector must be an opponent of its controller. Suppose
a battle's protector stops being a legal one while creatures are attacking the battle. Is a new protector
chosen right away, or only once nothing is attacking it?

With printed Sieges such as Invasion of Segovia this doesn't come up. The protector becomes illegal only by
gaining control of the Siege, and that already removes it from combat. The test uses a made-up battle with no
battle type, protected by its own controller, that turns into a Siege while it is attacked.

> Oracle, Invasion of Segovia: "(As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)"

**The engine now.** Right away. The controller chooses an opponent as the new protector. The change of
protector then removes the battle from combat (506.4), so it takes no combat damage from those attackers.

**The alternative.** Wait until no creature is attacking the battle. The old protector stays for now, the
battle is still being attacked, and it takes combat damage as normal.

**Rules.**

> CR 704.5y: "If a battle’s protector is a player who can’t be its protector, that battle’s controller chooses an appropriate player to become its protector. If no player can be chosen this way, the battle is put into its owner’s graveyard. See rule 310, “Battles.”"
>
> CR 704.5x: "If a battle has no player in the game designated as its protector and no attacking creatures are currently attacking that battle, that battle’s controller chooses an appropriate player to be its protector based on its battle type. If the battle has no battle type, its controller must be chosen. If no player can be chosen this way, the battle is put into its owner’s graveyard. See rule 310, “Battles.”"
>
> CR 310.11: "If a battle that isn’t being attacked has no player designated as its protector, or its protector is a player who can’t be its protector, its controller chooses an appropriate player to be its protector. If no player can be chosen this way, the battle is put into its owner’s graveyard. This is a state-based action (see rule 704)."
>
> CR 310.12a: "As a Siege enters the battlefield, its controller must choose its protector from among their opponents. Only an opponent of a Siege’s controller can be its protector."
>
> CR 310.9a: "As a battle enters the battlefield, its controller chooses a player to be its protector. Which players may be chosen as its protector are determined by its battle type (see rule 310.12). If it has no battle types, only its controller can be its protector."
>
> CR 506.4: "A permanent is removed from combat if it leaves the battlefield, if its controller or protector changes"

**Rulings.** Invasion of Segovia's (35 battles share these texts). None is about this exact case:

> Invasion of Segovia (2023-04-14): "A Siege's controller can't be its protector. If a Siege's protector ever gains control of it, they choose a new player to be its protector. This is a state-based action."
>
> Invasion of Segovia (2023-04-14): "In a multiplayer game, if the protector of a battle leaves the game and that battle is not currently being attacked, its controller chooses a new protector for it as a state-based action. If it is being attacked, its controller chooses a new protector for it once no creatures are attacking it. This means that it continues to be attacked and can be dealt combat damage as normal."
>
> Invasion of Segovia (2023-04-14): "If a battle that's being attacked somehow stops being a battle, it is removed from combat. Similarly, if its controller changes in the middle of combat, it is removed from combat."
>
> Invasion of Segovia (2023-04-14): "If a non-battle permanent that is already on the battlefield become a copy of a Siege, its controller chooses one of their opponents to be that battle's protector. However, it will most likely be put into its owner's graveyard because it has no defense counters (see below)."
>
> Invasion of Segovia (2023-04-14): "As a Siege enters the battlefield, its controller chooses an opponent to be its protector."

The entry lacks a ruling on a joke card that treats the two actions as separate (its numbers are from the
older rules, where today's 704.5x and 704.5y were 704.5w and 704.5x):

> Rules Lawyer (2025-01-24): "Battles you control with no player in the game designated as their protector do not get a new protector. In this state, they'll be impossible to attack. Even Rules Lawyer has weaknesses. (704.5w)"
>
> Rules Lawyer (2025-01-24): "If you control a Siege and you're also its protector, you'll continue to be its protector. Good luck attacking it. (704.5x)"

The other rulings the entry quotes are about who may attack or block for a battle and about battles that are
also creatures. The rest are about defense counters, copies and convoke.

**Recommendation: keep. Confidence: high.** 704.5y tells you to choose a new protector and gives no exception
for combat. The rule just before it, 704.5x, does have one, so the difference looks intended. The multiplayer
ruling makes the battle wait only when its protector left the game, which is 704.5x's case. The best argument
against is the grammar of 310.11: "a battle that isn't being attacked" is the subject of both halves of the
sentence. But 310.11 doesn't forbid the change during combat, so following 704.5y breaks no rule.

**Cards affected.** No printed battle in an ordinary game.

### Copy (rows 73–75)

#### 73. `copy-exception-color-retained-from-earlier-copy-effects`

**Question.** Vesuvan Doppelganger copies a creature but not its color. Its upkeep ability lets it
switch to another creature, again without the color. Suppose another copy effect has already
changed the Doppelganger's color when it switches. Does it keep that color, or its printed blue?

Example: the Doppelganger's upkeep ability is on the stack, targeting the white Serra Angel. In
response, Cytoshape makes the Doppelganger a copy of the red Hill Giant until end of turn. Then the
upkeep ability resolves. What color is the Serra Angel it becomes?

> Oracle, Vesuvan Doppelganger: "You may have this creature enter as a copy of any creature on the battlefield, except it doesn't copy that creature's color and it has "At the beginning of your upkeep, you may have this creature become a copy of target creature, except it doesn't copy that creature's color and it has this ability.""
>
> Oracle, Cytoshape: "Choose a nonlegendary creature on the battlefield. Target creature becomes a copy of that creature until end of turn."

**The engine now.** A red Serra Angel this turn, and a blue one once Cytoshape's effect ends. The
Doppelganger keeps the color it would have without the newest copy effect, and that is worked out
again whenever anything changes.

**The alternative.** "Original values" means the values the object started with, whatever other
copy effects apply. Then it is a blue Serra Angel the whole time. (The entry also describes a third
behavior, red even after Cytoshape has ended. It was a bug, since fixed, and not a reading.)

**A more common case the entry misses.** Evil Twin (blue and black) enters as a copy of a Vesuvan
Doppelganger. By the ruling below it is blue and has the upkeep ability. Next upkeep it becomes a
copy of Serra Angel. Under the engine's reading it stays blue. Under the alternative it goes back
to Evil Twin's printed blue and black. (This follows from reading the engine's code; no test covers
it.)

**Rules.**

> CR 707.9c: "Some copy effects specifically state that they don’t copy certain characteristics and the affected objects instead retain their original values. Copy effects may also simply state that certain characteristics are not copied."
>
> CR 613.1: "Then all applicable continuous effects are applied in a series of layers in the following order:"
>
> CR 613.2a: "Layer 1a: Copiable effects are applied. This includes copy effects (see rule 707, “Copying Objects”)"
>
> CR 613.7: "An effect with an earlier timestamp is applied before an effect with a later timestamp."
>
> CR 707.2: "as modified by other copy effects, by its face-down status"

**Rulings.** None covers a second copy effect applied before this one. These bear on it:

> Vesuvan Doppelganger (2007-09-16): "Vesuvan Doppelganger copies the mana cost of the creature it's copying but doesn't copy its color."
>
> Vesuvan Doppelganger (2007-09-16): "If another creature copies Vesuvan Doppelganger, the new creature will become a copy of whatever Vesuvan Doppelganger is copying except for its color, will copy Vesuvan Doppelganger's color, and will gain Vesuvan Doppelganger's triggered ability."
>
> Vesuvan Doppelganger (2007-09-16): "Vesuvan Doppelganger copies a face-down creature, it becomes a face-up 2/2 blue creature with no name and no abilities other than the one it gives itself."
>
> Cytoshape (2006-05-01): "At the end of the turn, the creature reverts to what it was before. If two Cytoshapes affect the same creature on the same turn, they’ll both wear off at the same time."
>
> Cytoshape (2006-05-01): "The creature copies the printed values of the chosen creature, plus any copy effects that have been applied to it."
>
> Mirrorweave (2008-05-01): "As the turn ends, the other creatures revert to what they were before. If two Mirrorweaves are cast on the same turn, they’ll both wear off at the same time."
>
> Mirrorweave (2008-05-01): "If the targeted creature is a token, each other creature copies the original characteristics of that token as stated by the effect that put it onto the battlefield."

(Other rulings of these three cards are about targeting, timing, flip cards, text changes, counters
and creatures that stop being creatures.)

**Recommendation: keep. Confidence: medium.** Copy effects apply one after another in the order
they were created. When the newest one applies, the object already has the color the earlier one
gave it, and "doesn't copy that creature's color" simply leaves that color alone. The Evil Twin case
points the same way: the ruling makes blue the color the Twin copied, so blue is what it has to
keep. The best argument against is the word "original" in 707.9c, which can be read as "printed", as
Mirrorweave's ruling uses it for a token's own characteristics.

**Cards affected.** Vesuvan Doppelganger, when a temporary copy effect (Cytoshape, Mirrorweave) hits
it in response to its upkeep ability; and any creature that copied a Doppelganger and then uses the
upkeep ability it gained. The entry's list has only the first.

#### 74. `copy-exception-adding-a-color-copies-color-defining-abilities`

**Question.** Some copy effects add a color: "black ... in addition to its other colors". Two kinds
of creature don't get their color from a mana cost. Some have a color indicator (the colored dot on
Rograkh, Dryad Arbor and most back faces). Some have an ability that defines their color (devoid, or
Transguild Courier's "is all colors"). Does the copy still get the indicator or the ability?

Example: Rograkh costs {0} and is red by its indicator. It dies while you control Ratadrabik. Is
the token black and red, or only black?

> Oracle, Ratadrabik of Urborg: "Whenever another legendary creature you control dies, create a token that's a copy of that creature, except it's not legendary and it's a 2/2 black Zombie in addition to its other colors and types."
>
> Oracle, The Jolly Balloon Man: "Create a token that's a copy of another target creature you control, except it's a 1/1 red Balloon creature in addition to its other colors and types and it has flying and haste."
>
> Oracle, Forerunner of Slaughter: "Devoid (This card has no color.)"

**The engine now.** Yes, both are copied. Ratadrabik's Rograkh is black and red. The Jolly Balloon
Man's copy of Forerunner of Slaughter ({B}{R}, devoid) has devoid, so it is colorless, although the
effect calls it red.

**The alternative.** Neither is copied. Ratadrabik's Rograkh is only black: its mana cost gives no
color and the indicator is gone. The Balloon Forerunner has no devoid and is black and red.

Each reading makes part of the card's words fail somewhere. The alternative loses "its other
colors" for creatures with an indicator. The engine loses "red" or "black" for creatures with
devoid.

**Rules.**

> CR 707.9d: "When applying a copy effect that doesn’t copy a certain characteristic, retains one or more original values for a certain characteristic, or provides a specific set of values for a certain characteristic, any characteristic-defining ability (see rule 604.3) of the object being copied that defines that characteristic is not copied. If that characteristic is color, any color indicator (see rule 204) of that object is also not copied. This rule does not apply to copy effects with exceptions that state the object is a certain card type, supertype, and/or subtype “in addition to its other types.” In those cases, any characteristic-defining ability that defines card type, supertype, and/or subtype is copied."
>
> CR 707.9b: "Some copy effects modify a characteristic as part of the copying process. The final set of values for that characteristic becomes part of the copiable values of the copy."
>
> CR 707.2a: "A copy acquires the color of the object it’s copying because that value is derived from its mana cost or color indicator."
>
> CR 105.3: "If an effect gives an object a new color, the new color replaces all previous colors the object had (unless the effect said the object became that color “in addition” to its other colors)."
>
> CR 702.114a: "Devoid is a characteristic-defining ability. “Devoid” means “This object is colorless.”"
>
> CR 613.3: "Within layers 2–6, apply effects from characteristic-defining abilities first (see rule 604.3), then all other effects in timestamp order (see rule 613.7)."
>
> CR 101.1: "Whenever a card’s text directly contradicts these rules, the card takes precedence."

**Rulings.** No ruling mentions devoid or a color indicator together with a copy (checked across all
cards, also in the newer data). Two say what "in addition to its other colors" is meant to do:

> Ratadrabik of Urborg (2022-09-09): "Except for power and toughness, the token copies only what was printed on the original creature (unless that creature is copying something else; see below) and adds the color black and the creature type Zombie."
>
> Invasion of Amonkhet (2023-04-14): "Lazotep Convert has received an update to its official rules text to clarify that it keeps its other colors and types as part of its copy effect."
>
> The Jolly Balloon Man (2024-09-20): "Except for the listed exceptions, the token created by The Jolly Balloon Man's ability copies exactly what was printed on the original creature and nothing else (unless that creature is copying something else or is a token; see below)."

On devoid itself:

> Forerunner of Slaughter (2015-08-25): "A card with devoid is just colorless. It’s not colorless and the colors of mana in its mana cost."
>
> Forerunner of Slaughter (2015-08-25): "Other cards and abilities can give a card with devoid color. If that happens, it’s just the new color, not that color and colorless."

(The second is about effects that apply after devoid. A color added while copying comes before it.
The other rulings of these cards are about enters abilities, {X}, tokens, battles and transforming.)

**Recommendation: close call, lean keep. Confidence: low.** The question is whether "red in addition
to its other colors" is "a specific set of values". In plain words it isn't: the result depends on
what is copied. Dropping the indicator would also contradict the cards ("in addition to its other
colors") and Lazotep Convert's ruling ("keeps its other colors"). Creatures with an indicator are
much more common than ones with devoid. The best argument against is strong. 707.9d exempts only
exceptions that add *types*, which suggests that ones that add a color fall under the rule. For
devoid, the alternative also gives the more natural result, a red Balloon. The entry itself says
the text leans to the alternative; if you read rules strictly by their wording, switch.

**Cards affected.** The Jolly Balloon Man, Ratadrabik of Urborg, Lazotep Convert (the back of
Invasion of Amonkhet) and Olag, Ludevic's Hubris. The entry understates how often this comes up:
Ratadrabik meets it with Rograkh and with the many legendary back faces that have an indicator, such
as Tovolar, the Midnight Scourge. Ulalek, Fused Atrocity is the main legendary creature with devoid.

#### 75. `copy-of-a-trigger-never-put-on-the-stack`

**Question.** In a multiplayer game an opponent at 2 life casts Reanimate on Elvish Visionary (mana
value 2). The Visionary enters, its ability triggers, and the life loss makes that player lose
before the ability goes on the stack. You control Aboleth Spawn, whose ability triggered too. The
ability you would copy never reached the stack. Do you get a copy? And if it needed a target, as
Man-o'-War's does, who chooses it?

> Oracle, Aboleth Spawn: "Whenever a creature entering under an opponent's control causes a triggered ability of that creature to trigger, you may copy that ability. You may choose new targets for the copy."
>
> Oracle, Elvish Visionary: "When this creature enters, draw a card."
>
> Oracle, Man-o'-War: "When this creature enters, return target creature to its owner's hand."
>
> Oracle, Reanimate: "Put target creature card from a graveyard onto the battlefield under your control. You lose life equal to that card's mana value."

**The engine now.** You get the copy, but with no choices filled in, because nobody ever made any.
Elvish Visionary's copy draws you a card. Man-o'-War's copy has no target and does nothing. A modal
ability's copy has no mode. The engine treats an ability that was taken off the stack for lack of a
legal target the same way.

**The alternatives.** (a) There is nothing to copy: you don't draw. (b) You make the missing choices:
your Man-o'-War copy returns a creature you pick. (c) A copy with no target still does the parts of
its effect that don't need one. That changes nothing for these two cards.

**Rules.**

> CR 603.2: "Whenever a game event or game state matches a triggered ability’s trigger event, that ability automatically triggers. The ability doesn’t do anything at this point."
>
> CR 800.4d: "If a triggered ability that would be controlled by a player who has left the game would be put onto the stack, it isn’t put on the stack."
>
> CR 707.10: "To copy a spell, activated ability, or triggered ability means to put a copy of it onto the stack; ... A copy of a spell or ability copies both the characteristics of the spell or ability and all decisions made for it, including modes, targets, the value of X, and additional or alternative costs."
>
> CR 603.3c: "If a triggered ability is modal, its controller announces the mode choice when putting the ability on the stack."
>
> CR 603.3d: "The remainder of the process for putting a triggered ability on the stack is identical to the process for casting a spell listed in rules 601.2c–d."
>
> CR 115.7d: "If an effect allows a player to “choose new targets” for a spell or ability, the player may leave any number of the targets unchanged, even if those targets would be illegal."

Three rules the entry doesn't cite. The first supports the engine: an ability waiting to go on the
stack already counts as one with a source. The other two support (a): only an ability *on the stack*
is an object.

> CR 113.7: "The source of a triggered ability (other than a delayed triggered ability) on the stack, or one that has triggered and is waiting to be put on the stack, is the object whose ability triggered."
>
> CR 109.1: "An object is an ability on the stack, a card, a copy of a card, a token, a spell, a permanent, or an emblem."
>
> CR 113.1c: "An ability can be an activated or triggered ability on the stack. This kind of ability is an object."

**Rulings.** None covers copying a trigger whose controller has left. On the copy's choices:

> Aboleth Spawn (2022-06-10): "If the ability is modal (that is, it has a bulleted list of choices), the copy will have the same mode(s). You can't choose new ones."
>
> Aboleth Spawn (2022-06-10): "The copy will have the same targets as the ability it's copying unless you choose new ones. You may change any number of the targets, including all of them or none of them. If, for one of the targets, you can't choose a new legal target, then it remains unchanged (even if the current target is illegal)."
>
> Aboleth Spawn (2022-06-10): "Aboleth Spawn's ability will always go on the stack on top of the entering creature's triggered ability that caused it to trigger. The copy it creates will be created on the stack on top of the entering creature's triggered ability and the copy will resolve before that ability."

(Firebender Ascension has the same three, dated 2025-10-02.) On the original being gone:

> Rings of Brighthearth (2020-11-10): "The triggered ability of Rings of Brighthearth and the copy it creates both resolve before the ability that caused it to trigger. They resolve even if that ability is countered."

On the player who leaves (the entry lacks Fecundity's):

> Reanimate (2025-09-19): "If any abilities trigger on the creature entering the battlefield, those abilities resolve after you lose life. If losing life results in you losing the game, those abilities won't resolve."
>
> Reanimate (2025-09-19): "In a multiplayer game, if a player leaves the game, all cards that player owns leave as well. If you leave the game, the creature you control from Reanimate is exiled."
>
> Fecundity (2018-12-07): "In a multiplayer game, if a player loses the game, triggered abilities that player controls are removed from the stack and no more from that player can be added."

(Strict Proctor's rulings say its ability goes on the stack above the one that triggered it. The
rest are about what counts as a triggered ability, and firebending.)

**Recommendation: close call, lean keep. Confidence: low.** Aboleth Spawn says to copy "that
ability", the one that triggered, and it did trigger. The original needn't still be on the stack:
countered abilities are copied. So the untargeted copy is sound. The two rulings on modes and targets
rule out (b), since you can only keep or change choices that exist. The best argument against is that
a countered ability was once on the stack and this one never was. The rules call an ability an
object only on the stack, so a judge could say there is nothing to copy (a).

**Cards affected.** Only Aboleth Spawn, when an opponent leaves the game at that moment. The entry
also lists Firebender Ascension, but wrongly: it copies abilities of creatures *you* control, so if
that player leaves, the Ascension's own trigger goes too. Both cards do meet the related case of an
ability with no legal target.

### Decisions and policies (rows 76–78)

#### 76. `together-choice-completed-by-the-player`

**Question.** Some choices need objects that belong together: "two cards from a single graveyard",
"cards with different names". What should the engine do when a player (usually a program) answers
with objects that don't? Example: for Jötun Grunt's upkeep cost, the player picks one card from each
of two graveyards.

> Oracle, Jötun Grunt: "Cumulative upkeep—Put two cards from a single graveyard on the bottom of their owner's library."
>
> Oracle, Night Soil: "{1}, Exile two creature cards from a single graveyard: Create a 1/1 green Saproling creature token."

**The engine now.** It keeps the first chosen card that can be part of a legal set, then asks the
player to pick the missing card from the same graveyard. If only one legal card is left, it is taken
without asking. If the player gives no useful answer, the first card listed is taken, in turn order.

**The alternatives.** (a) Ignore the answer and take the first legal set in turn order: the player's
choice counts for nothing. (b) Treat a wrong answer as not paying: Jötun Grunt would be sacrificed.
(c) For costs of casting and activating, take the whole action back, as the rules do for an illegal
action: Night Soil's activation would be undone.

**Rules.** No rule says how a program should handle a wrong answer. The nearest ones:

> CR 608.2d: "The player can’t choose an option that’s illegal or impossible"
>
> CR 118.3: "A player can’t pay a cost without having the necessary resources to pay it fully."
>
> CR 734.1: "If a player takes an illegal action or starts to take an action but can’t legally complete it, the entire action is reversed and any payments already made are canceled."
>
> CR 734.2: "The player may redo the reversed action in a legal way or take any other action allowed by the rules."

**Rulings.** These confirm what a legal choice is, not what to do with an illegal one:

> Jötun Grunt (2006-07-15): "When paying Jötun Grunt’s cumulative upkeep, you may choose a different graveyard for each age counter. For example, if it has three age counters on it, you may put four cards from your graveyard on the bottom of your library and two cards from your opponent’s graveyard on the bottom of their library. However, you can’t put five cards from your graveyard on the bottom of your library and one card from your opponent’s graveyard on the bottom of their library."
>
> Night Soil (2008-10-01): "The two creature cards are exiled as a cost. No one can respond to this. If no graveyard has two creature cards in it, the cost can’t be paid."

(Fabrication Foundry has no rulings. Atraxa, Grand Unifier's two are about battles and about cards
with several types. The Capitoline Triad's eleven are about historic cards, its cost and its emblem.)

**Recommendation: keep. Confidence: medium.** At a real table a player who picks an illegal pair is
told so and picks again. The engine does the same and keeps the part of the answer that was fine. No
legal choice is changed by this. The best argument against is (c): for a cost of casting or
activating, 734.1 reverses the action, so the player could also decide not to go through with it.
But 734.2 lets them redo it at once, so the usual result is the same.

**Cards affected.** Jötun Grunt, Night Soil, Fabrication Foundry, The Capitoline Triad, sacrifices
and discards of cards with different names, and similar costs and searches. It matters only when a
player gives an illegal answer.

#### 77. `of-chosen-values-chosen-separately`

**Question.** You have decided that Stinging Study's controller picks which commander "a commander
you own" means as the spell resolves. What if one ability had two such phrases? A made-up example:
"Draw X cards, where X is the power of a creature you control. Then you gain X life, where X is the
toughness of a creature you control." Is that one creature for both, or a new choice each time? And
if the phrase sits inside an instruction repeated for each opponent, is it chosen once or for each?

> Oracle, Stinging Study: "You draw X cards and you lose X life, where X is the mana value of a commander you own on the battlefield or in the command zone."

**The engine now.** Each phrase is its own choice, made just before the instruction that uses it. You
may pick the same creature or different ones. In "for each opponent, ... a creature that player
controls", there is a choice for each opponent. (Stinging Study has one phrase, so it has one choice,
used for both the cards and the life.)

**The alternatives.** (a) One choice for the whole ability: the creature whose power you used is the
one whose toughness you use. (b) Separate choices, but all made at the start, before you draw. You
couldn't change your mind after seeing the cards.

**Rules.**

> CR 608.2d: "If an effect of a spell or ability offers any choices other than choices already made as part of casting the spell, activating the ability, or otherwise putting the spell or ability on the stack, the player announces these while applying the effect."
>
> CR 608.2c: "The controller of the spell or ability follows its instructions in the order written. ... read the whole text and apply the rules of English to the text."
>
> CR 608.2h: "If an effect requires information from the game (such as the number of creatures on the battlefield), the answer is determined only once, when the effect is applied."
>
> CR 608.2e: "In these cases, the choices for the first action are made in APNAP order, and then the first action is processed simultaneously."

**Rulings.** Stinging Study's two:

> Stinging Study (2021-04-16): "If you own multiple commanders on the battlefield and/or in the command zone, you choose one of them as Stinging Study resolves to determine the value of X."
>
> Stinging Study (2021-04-16): "If your commander is under the control of another player as Stinging Study resolves, it is still on the battlefield and will still be used to determine the value of X."

Neither covers two phrases. The entry lacks three rulings on other cards that treat repeated,
untargeted choices as separate ones:

> Calamity, Galloping Inferno (2024-04-12): "You don't have to choose the same creature both times for Calamity's triggered ability."
>
> Sheltering Ancient (2006-07-15): "You may choose a different creature to put each counter on, but you can also choose the same creature multiple times. The creatures don’t have to be controlled by the same opponent."
>
> Cataclysm (2004-10-04): "If you control a permanent with more than one type, you can choose that same permanent for more than one of the choices if you want to."

**Recommendation: keep. Confidence: medium.** Card text that means the same creature says "that
creature"; "a creature you control" twice names two choices. The three rulings above work the same
way, though in each the instruction itself is repeated or lists several things. The best argument
against is that both values in one sentence might be meant to describe one creature, but then the
card would say so.

**Cards affected.** No printed card. A text search of all cards, also in the newer data, finds only
Stinging Study with such a value; others say "the greatest ...", which leaves no choice.

#### 78. `x-announced-beyond-a-million-is-unpayable`

**Question.** The rules set no limit on the X a player may announce. The engine stores numbers in a
limited size, so it needs one. What happens if a player announces X = 2,000,000 for Blaze, or pays
2,000,000 life to Toxic Deluge?

> Oracle, Blaze: "Blaze deals X damage to any target."
>
> Oracle, Toxic Deluge: "As an additional cost to cast this spell, pay X life."
>
> Oracle, Chorus of the Conclave: "As an additional cost to cast creature spells, you may pay any amount of mana. If you do, that creature enters with that many additional +1/+1 counters on it."

**The engine now.** Any X above 1,000,000 counts as one that can't be paid. The spell or activation is
taken back and the player still has priority. The same goes for Chorus of the Conclave's "any amount
of mana". Before this, a huge X could crash the engine or be cut down to a small number.

**The alternatives.** (a) Replace the answer by the greatest X the player can pay: the player would
cast something they didn't announce. (b) Allow the largest number the engine can store: doubling X
could then overflow. (c) Store bigger numbers everywhere: the same question further out.

**Rules.**

> CR 107.3a: "the controller of that spell or ability chooses and announces the value of X as part of casting the spell or activating the ability."
>
> CR 107.1: "The only numbers the Magic game uses are integers."
>
> CR 601.2h: "Partial payments are not allowed. Unpayable costs can’t be paid."
>
> CR 734.1: "If a player takes an illegal action or starts to take an action but can’t legally complete it, the entire action is reversed and any payments already made are canceled."
>
> CR 734.2: "When reversing illegal spells and abilities, the player who had priority retains it and may take another action or pass."
>
> CR 119.4: "the player may do so only if their life total is greater than or equal to the amount of the payment."

**Rulings.** None sets a limit on X. One, on a card the entry doesn't name, shows that very large
values are expected to be legal:

> Luck Bobblehead (2024-03-08): "If X is a very large number, you may be required to roll more dice than you physically can in a reasonable time frame. In such cases, we encourage you to use digital resources for simulating die rolls or generating random numbers."

(Blaze has no rulings. Helix Pinnacle's two are about its upkeep trigger. Chorus of the Conclave's
three are about where its ability works and convoke. Toxic Deluge's two are about which creatures are
affected and casting it without paying its mana cost.)

**Recommendation: keep. Confidence: high.** This is a limit of the program, not a reading of the
rules. If the player can't pay a million, the rules give the same result. The limit matches the one
million you already have for "choose a number" (`unbounded-number-ceiling`). The best argument
against is a player who really has more than that, for example 3,000,000 life after a loop, and wants
to pay 2,000,000 to Toxic Deluge. The rules allow it and the engine doesn't. X = 1,000,000 would do
the same job in almost any game.

**Cards affected.** Every spell and ability with X in its cost, and Chorus of the Conclave, but only
with an X above a million.

### Ending the game (rows 79–80)

#### 79. `if-you-dont-pay-as-unless-in-loops`

**Question.** A loop of mandatory actions is a draw. A loop with an optional action isn't. For "do
this unless you pay", the rules say that refusing to pay doesn't count as an optional action. Is "you
may pay. If you don't, do this" treated the same?

Example, with a made-up enchantment: "Whenever a creature dies, you may pay {1}. If you don't, return
that card to the battlefield." A 0/0 creature dies and comes back forever, and each time you could
stop it by paying {1}. You keep refusing. Is the game a draw? Real cards with such offers:

> Oracle, Chaos Spewer: "When this creature enters, you may pay {2}. If you don't, blight 2."
>
> Oracle, Smothering Tithe: "Whenever an opponent draws a card, that player may pay {2}. If the player doesn't, you create a Treasure token."
>
> Oracle, Breeding Pool: "As this land enters, you may pay 2 life. If you don't, it enters tapped."
>
> Oracle, Erebos, Bleak-Hearted: "Whenever another creature you control dies, you may pay 2 life. If you do, draw a card."

**The engine now.** Yes. Refusing such a payment doesn't stop the loop from being mandatory, so the
game is a draw. Refusing an offer with only an "If you do" part, such as Erebos's, is still an
optional action, and a loop with it isn't a draw.

**The alternative.** Only effects that use the word "unless" count. Refusing to pay {1} would be
an optional action, so the loop would not be a draw. The engine would run it until it hits its limit
on actions.

**Rules.** The first is the rule in question. The second settles it, and the entry doesn't cite it:

> CR 733.6: "If a loop contains an effect that says “[A] unless [B],” where [A] and [B] are each actions, no player can be forced to perform [B] to break the loop. If no player chooses to perform [B], the loop will continue as though [A] were mandatory."
>
> CR 118.12a: "Some spells, activated abilities, and triggered abilities read, “[Do something] unless [a player does something else].” This means the same thing as “[A player may do something else]. If [that player doesn’t], [do something].”"
>
> CR 104.4b: "If a game that’s not using the limited range of influence option (including a two-player game) somehow enters a “loop” of mandatory actions, repeating a sequence of events with no way to stop, the game is a draw. Loops that contain an optional action don’t result in a draw."
>
> CR 733.4: "If a loop contains only mandatory actions, the game is a draw."

**Rulings.** No ruling speaks of a loop with such a payment. Three describe the payment as the way to
avoid the effect, or its timing:

> Tidal Flats (2004-10-04): "Can be used more than once in a turn. Each time, the opponent can pay to prevent giving first strike to a creature, but this payment only stops the current activation and not future activations of Tidal Flats."
>
> Tidal Flats (2004-10-04): "The payment is made when the Tidal Flats effect resolves."
>
> Knight of the Mists (2004-10-04): "If no other Knights are on the battlefield, pay the mana or destroy this card."

(The entry quotes the rulings of ten more cards: Mox Diamond, Primordial Ooze, Smothering Tithe,
Chaos Spewer, Temple of the Dragon Queen, Isu the Abominable, Erebos, Imprison, Transmute Artifact,
Winter's Chill. They are about blighting, devotion, timing and other things, not loops.)

**Recommendation: keep. Confidence: high.** 118.12a says the two wordings mean the same thing, so
733.6 covers both. The entry calls itself provisional because "the CR names only the 'unless'
wording"; that is wrong, and 118.12a should be added. You already relied on that rule on Nov 19
(`unless-any-player-pays-offers-everyone`). What is left is small. 118.12a speaks of spells and of
activated and triggered abilities, so lands like Breeding Pool, whose choice is made as they enter,
are covered only by analogy. So are cards with both parts ("If you do, ... Otherwise, ...", Rent Is
Due).

**Cards affected.** By the entry's count, 69 cards, mostly lands that enter tapped unless you pay
life or reveal a card, and only inside an endless loop. A real case would be Breeding Pool among the
lands that Worldgorger Dragon and Animate Dead exile and return forever. The entry notes a gap: Imprison, Transmute
Artifact and Winter's Chill aren't handled this way yet, but none can be part of such a loop.

#### 80. `highest-life-total-tie-is-part-of-the-win`

**Question.** Celestial Convergence enters with seven omen counters and loses one each upkeep. When
they are gone, the player with the highest life total wins. Its last sentence says a tie for highest
life total is a draw, without repeating "if there are no omen counters". You cast it with both players
at 20 life. Is the game a draw at your very next upkeep?

> Oracle, Celestial Convergence: "This enchantment enters with seven omen counters on it. / At the beginning of your upkeep, remove an omen counter from this enchantment. If there are no omen counters on this enchantment, the player with the highest life total wins the game. If two or more players are tied for highest life total, the game is a draw."

**The engine now.** No. The tie is checked only when the last counter is gone. At 20 life each, the
next upkeep just removes a counter. If the players are still tied when the seventh counter comes off,
the game is a draw.

**The alternative.** Each sentence stands alone. Any tie at any of your upkeeps ends the game in a
draw, so in this example the card would end the game at once.

**Rules.** The second is the most useful one, and the entry doesn't cite it:

> CR 104.4c: "An effect may state that the game is a draw."
>
> CR 608.2c: "In some cases, later text on the card may modify the meaning of earlier text ... Don’t just apply effects step by step without thinking in these cases—read the whole text and apply the rules of English to the text."
>
> CR 104.2b: "An effect may state that a player wins the game."

**Rulings.** Celestial Convergence has none, in the repository's data or in the newer data. Divine
Intervention, the other card that counts down to an ending, says "the game is a draw" only for its
last counter:

> Oracle, Divine Intervention: "When you remove the last intervention counter from this enchantment, the game is a draw."

A scheme card uses the same tie sentence the same way, to finish the instruction just before it:

> Oracle, Your Inescapable Doom: "this scheme deals damage equal to the number of doom counters on it to the opponent with the highest life total among your opponents. If two or more players are tied for highest life total, you choose one."

**Recommendation: keep. Confidence: high.** The last sentence answers the question the one before it
raises: who wins if nobody is alone at the top? Read on its own, it would make the seven counters
nearly pointless. The best argument against is purely literal: the sentence has its own "if" and
doesn't mention the counters.

**Cards affected.** Celestial Convergence only.

### Players and multiplayer (rows 81–86)

#### 81. `range-combat-conditions-combined`

**Question.** This matters only in games with a limited range of influence (Emperor, Grand Melee),
where each player's cards reach only players within a set number of seats. A triggered ability
triggers only if its whole trigger event happens within its controller's range. Say the range is 1
in a five-player game. You enchant your left neighbor's creature with Luminous Wake. That creature
attacks the next player over, who is out of your range. Do you gain 4 life?

> Oracle, Luminous Wake: "Enchant creature / Whenever enchanted creature attacks or blocks, you gain 4 life."
>
> Oracle, Farrel's Mantle: "Enchant creature / Whenever enchanted creature attacks and isn't blocked, its controller may have it deal damage equal to its power plus 2 to another target creature. If that player does, the attacking creature assigns no combat damage this turn."
>
> Oracle, Reaper's Talisman: "Whenever equipped creature attacks, it gains deathtouch until end of turn. / Whenever equipped creature attacks alone, defending player loses 2 life and you gain 2 life. / Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)"

You already decided the simple cases (`range-combat-trigger-events`, Oct 21): for "attacks",
"blocks" and "becomes blocked", only what the trigger condition names has to be in range. This row
asks whether that also covers "attacks or blocks", "attacks alone", "attacks and isn't blocked", and
the same conditions with a time limit ("this turn", "for the first time each turn").

**The engine now.** Yes, it covers them all. You gain 4 life. Farrel's Mantle on your neighbor's
unblocked creature also triggers, whoever that creature attacked. If the condition names the other
side ("blocks or becomes blocked by one or more creatures", as on Godsend), that side must be in
range too.

**The alternative.** Apply your decision to the simple conditions only. Luminous Wake would then stay
silent in the example, although an Aura that said only "Whenever enchanted creature attacks" would
trigger. "Attacks and isn't blocked" would need the attacked player in range as well.

**Rules.**

> CR 801.7: "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller."
>
> CR 801.7: "The ability of Rob’s first Aura triggers because the entire event (Runeclaw Bear becomes blocked) happens within Rob’s range of influence. The ability of Rob’s second Aura doesn’t trigger, however, because that event includes the blocking creature, which is out of Rob’s range."
>
> CR 509.3g: "An ability that reads “Whenever [a creature] attacks and isn’t blocked, . . .” triggers if no creatures are declared as blockers for that creature."
>
> CR 506.5: "A creature attacks alone if it’s the only creature declared as an attacker during the declare attackers step."

**Rulings.** No ruling mentions both a range of influence and a combat trigger; six cards' rulings
mention a range of influence at all, and they are about winning, drawing, life totals and tokens.
These describe the events themselves:

> Luminous Wake (2010-06-15): "When the enchanted creature blocks, Luminous Wake’s ability triggers just once, even if that creature somehow blocked multiple attacking creatures."
>
> Luminous Wake (2010-06-15): "The controller of Luminous Wake (who is not necessarily the controller of the enchanted creature) controls the triggered ability and gains life when it resolves. In other words, if you enchant your opponent’s creature with Luminous Wake, you — not your opponent — gain life whenever that creature attacks or blocks."
>
> Cloak of Confusion (2013-04-15): "An ability that triggers when something “attacks and isn’t blocked” triggers in the declare blockers step after blockers are declared if (1) that creature is attacking and (2) no creatures are declared to block it. It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step."
>
> Farrel's Mantle (2013-04-15): "An ability that triggers when something “attacks and isn’t blocked” triggers in the declare blockers step after blockers are declared if (1) that creature is attacking and (2) no creatures are declared to block it. It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step."
>
> Bilbo's Ring (2023-06-16): "A creature attacks alone if it's the only creature declared as an attacker during the declare attackers step. For example, Bilbo's Ring's second ability won't trigger if you attack with multiple creatures and all but one of them are removed from combat."
>
> Sigil of Valor (2015-06-22): "A creature attacks alone if it's the only creature declared as an attacker during the declare attackers step (including creatures controlled by your teammates, if applicable). For example, Sigil of Valor's ability won't trigger if you attack with multiple creatures and all but one of them are removed from combat."
>
> Reaper's Talisman (2021-07-23): "When the equipped creature attacks alone, it causes both abilities to trigger."

Other rulings: the entry also quotes the rest of the rulings of the cards it names (among them
Barreling Attack, Godsend, Infinite Authority and Imprison). They count triggers or explain other
parts of those cards.

**Recommendation: keep. Confidence: high.** The CR's own example settles the principle: an event
includes the other creature only when the condition names it. "Attacks or blocks" names nobody else,
and it would be odd for it to trigger less often than "attacks" by itself. "Isn't blocked" and
"alone" say that something is absent; they don't bring in another player. The best argument against
is that every attack has a defending player, so an attack on someone out of range isn't "entirely"
within range. You already rejected that argument for plain "attacks".

**Cards affected.** Limited-range games only: Luminous Wake, Contaminated Bond, Nettling Curse,
Farrel's Mantle, Bilbo's Ring, Reaper's Talisman, Barreling Attack and similar cards, when they are on
another player's creature.

#### 82. `range-damage-received-events`

**Question.** Again only in games with a limited range of influence. You enchant your left neighbor's
creature with Binding Agony. A creature controlled by the next player over, who is out of your range,
deals damage to it. Does Binding Agony trigger?

> Oracle, Binding Agony: "Enchant creature / Whenever enchanted creature is dealt damage, this Aura deals that much damage to that creature's controller."

**The engine now.** Yes. The event is the enchanted creature being dealt damage, and that creature is
in your range. It doesn't matter where the damage came from.

**The alternative.** The source is part of the event. Binding Agony would then stay silent in the
example, and would trigger only for damage from sources within your range.

**Rules.** The first two set the principle, as in row 81. The rest are about damage.

> CR 801.7: "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller."
>
> CR 801.7: "The ability of Rob’s first Aura triggers because the entire event (Runeclaw Bear becomes blocked) happens within Rob’s range of influence. The ability of Rob’s second Aura doesn’t trigger, however, because that event includes the blocking creature, which is out of Rob’s range."
>
> CR 120.1: "Objects can deal damage to battles, creatures, planeswalkers, and players. This is generally detrimental to the object or player that receives that damage. ... An object that deals damage is the source of that damage."
>
> CR 801.13b: "If a spell or ability creates an effect that prevents damage that would be dealt to a permanent or player, it can affect only permanents and players within the spell or ability’s controller’s range of influence. ... If a spell or ability creates an effect that prevents damage, but neither the source nor the would-be recipient of the damage is specified, it prevents damage only if both the source and recipient of that damage are within the spell or ability’s controller’s range of influence."
>
> CR 801.13b: "Rob is within Alex’s range of influence, but Carissa is not. Carissa casts Lightning Blast (“Lightning Blast deals 4 damage to any target.”) targeting Rob. In response, Alex casts Mending Hands (“Prevent the next 4 damage that would be dealt to any target this turn.”) targeting Rob. The damage to Rob is prevented."

801.13b is about preventing damage, not about triggers, but it is the closest rule. When an effect names
neither the source nor the recipient, both must be in range. When it names the recipient, only the
recipient must be. The last quotation is its example, which the entry doesn't mention: Mending Hands
names only the recipient, and it works although the source is out of range.

**Rulings.** None mentions a range of influence. Several treat damage from many sources as one event
of the permanent being dealt damage:

> Pain for All (2025-07-25): "If the enchanted creature is dealt damage by multiple sources at once, such as by two creatures blocking it, Pain for All’s last ability triggers only once. When that triggered ability resolves, the enchanted creature deals damage equal to the total amount of damage dealt to it to each opponent."
>
> Boros Reckoner (2017-03-14): "If Boros Reckoner is dealt damage by multiple sources at once, such as by two creatures blocking it, its ability triggers once and one target is dealt that much damage."
>
> Volatile Rig (2012-10-01): "If Volatile Rig is dealt damage by multiple sources at the same time (for example, multiple blocking creatures), its first triggered ability will trigger only once."
>
> Rite of Passage (2004-12-01): "If the creature is dealt damage by more than one source at the same time, it gets only one counter."
>
> Flumph (2021-07-23): "Flumph's ability only triggers once each time it is dealt damage, even if multiple sources are dealing damage to it at once."
>
> Wrathful Raptors (2023-11-10): "If multiple sources deal damage to a Dinosaur you control while you control Wrathful Raptors, most likely because multiple creatures blocked that Dinosaur, Wrathful Raptors's last ability triggers only once."
>
> Screaming Nemesis (2024-09-20): "If Screaming Nemesis is dealt damage by multiple sources at once, such as by two creatures blocking it, its last ability triggers once and one target is dealt that much damage."
>
> Zalto, Fire Giant Duke (2021-07-23): "If Zalto is dealt damage by multiple sources at the same time (usually creatures blocking it), you will only venture into the dungeon once."
>
> Grievous Wound (2024-09-20): "Grievous Wound's last ability triggers only once whenever enchanted player is dealt combat damage, no matter how many creatures deal combat damage to them at the same time."
>
> Cryoshatter (2025-07-25): "When the enchanted creature becomes tapped or is dealt damage, Cryoshatter’s last ability triggers. That creature will be destroyed when the ability resolves, even if Cryoshatter has left the battlefield or is somehow enchanting a different creature by then."

One more ruling says the same and is missing from the entry:

> Spiteful Sliver (2019-06-14): "If a Sliver is dealt damage by multiple sources at once (such as by two creatures blocking it), its ability triggers once and one target is dealt that much damage."

Other rulings: Binding Agony has none. The remaining rulings the entry quotes are about lethal
damage, dungeons, life gain and similar matters.

**Recommendation: keep. Confidence: medium.** "Is dealt damage" names the thing that receives the
damage and nothing else, just as "becomes blocked" names only the attacker in the CR's example. The
Mending Hands example points the same way. The best argument against is the word "entirely" in 801.7:
damage always has a source (120.1), so a judge could say that part of the event happened out of
range. This row and row 83 should get the same answer.

**Cards affected.** Limited-range games only: Binding Agony, Mortal Wound, Cryoshatter, and a
permanent's own "is dealt damage" ability (Boros Reckoner) when players have different ranges.

#### 83. `range-player-damage-events`

**Question.** The same as row 82, but a player is dealt the damage. In a game with a limited range of
influence, you enchant your left neighbor with Grievous Wound. The next player over, who is out of
your range, attacks your neighbor and deals combat damage. Does your neighbor lose half their life?

> Oracle, Grievous Wound: "Enchant player / Enchanted player can't gain life. / Whenever enchanted player is dealt damage, they lose half their life, rounded up."
>
> Oracle, Vengeful Pharaoh: "Whenever combat damage is dealt to you or a planeswalker you control, if this card is in your graveyard, destroy target attacking creature, then put this card on top of your library."

**The engine now.** No. For a player being dealt damage, the engine counts the source as part of the
event. The source is out of your range, so Grievous Wound doesn't trigger. This is the opposite of
what the engine does for a permanent (row 82). The difference wasn't chosen on purpose: when the
permanent case was settled, players weren't looked at.

**The alternative.** Treat players like permanents. The event is the player being dealt damage, so
Grievous Wound triggers in the example and your neighbor loses half their life. A condition that
names the source would still need the source in range. Pain Magnification is one:

> Oracle, Pain Magnification: "Whenever an opponent is dealt 3 or more damage by a single source, that player discards a card."

**Rules.**

> CR 801.7: "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller."
>
> CR 801.7: "The ability of Rob’s first Aura triggers because the entire event (Runeclaw Bear becomes blocked) happens within Rob’s range of influence. The ability of Rob’s second Aura doesn’t trigger, however, because that event includes the blocking creature, which is out of Rob’s range."
>
> CR 801.13b: "Rob is within Alex’s range of influence, but Carissa is not. Carissa casts Lightning Blast (“Lightning Blast deals 4 damage to any target.”) targeting Rob. In response, Alex casts Mending Hands (“Prevent the next 4 damage that would be dealt to any target this turn.”) targeting Rob. The damage to Rob is prevented."
>
> CR 120.1: "Objects can deal damage to battles, creatures, planeswalkers, and players. This is generally detrimental to the object or player that receives that damage. ... An object that deals damage is the source of that damage."
>
> CR 801.3: "Creatures can attack only opponents within their controller’s range of influence, planeswalkers controlled by those opponents, and battles protected by those opponents."
>
> CR 801.10: "Spells and abilities can’t affect objects or players outside their controller’s range of influence."
>
> CR 801.2a: "Different players may have different ranges of influence."

The entry doesn't mention the 801.13b example. It is about prevention, but the recipient there is a
player. An effect that names only that player works although the source is out of range.

**Rulings.** None mentions a range of influence. These describe the events:

> Grievous Wound (2024-09-20): "Grievous Wound's last ability triggers only once whenever enchanted player is dealt combat damage, no matter how many creatures deal combat damage to them at the same time."
>
> Grievous Wound (2024-09-20): "Grievous Wound's last ability triggers and resolves after the damage is dealt. For example, if the enchanted player has 10 life and is dealt 1 damage, that damage will reduce their life total to 9. Then Grievous Wound's ability will cause that player to lose 5 life, leaving their life total at 4."
>
> Vengeful Pharaoh (2011-09-22): "If multiple creatures deal combat damage to you simultaneously, Vengeful Pharaoh will only trigger once."
>
> Vengeful Pharaoh (2011-09-22): "If multiple creatures deal combat damage to you and to a planeswalker you control simultaneously, Vengeful Pharaoh will trigger twice. The first trigger will cause Vengeful Pharaoh to be put on top of your library. The second trigger will then do nothing, as Vengeful Pharaoh is no longer in your graveyard when it tries to resolve. Note that the second trigger will do nothing even if Vengeful Pharaoh is put back into your graveyard before it tries to resolve, as it's a different Vengeful Pharaoh than the one that was there before."
>
> Vengeful Pharaoh (2011-09-22): "If your own attacking creatures deal combat damage to you or a planeswalker you control (perhaps because combat damage was redirected), Vengeful Pharaoh will still trigger. You must target and destroy one of your own attacking creatures."

Two rulings the entry lacks also describe the event as the player being dealt damage:

> Chandra's Spitfire (2019-07-12): "The last ability of Chandra's Spitfire triggers just once for each event in which an opponent is dealt noncombat damage, regardless of how much damage that player is dealt."
>
> Wildfire Elemental (2019-07-12): "The last ability of Wildfire Elemental triggers once for each event in which an opponent is dealt noncombat damage, regardless of how much damage that player is dealt."

Other rulings: Grievous Wound's other two are about not gaining life. Vengeful Pharaoh's other three
are about its target and about being in the graveyard.

**Recommendation: switch. Confidence: medium.** Your decision for combat triggers was that only what
the condition names has to be in range. "Enchanted player is dealt damage" names the player and not
the source, exactly like "enchanted creature is dealt damage". Cards that care about the source say
so ("by a single source"). The rules give no reason to treat players and permanents differently, and
the entry's own Why says as much. The best argument for the engine is the same as in row 82: damage
always has a source, so the event isn't "entirely" within range. If that persuades you, switch row 82
instead, so that the two rows still agree.

**Cards affected.** Limited-range games only. The entry names Grievous Wound and Vengeful Pharaoh; the
wording is also on War Elemental, Sower of Discord, Chandra's Spitfire, Wildfire Elemental and Massacre
Girl, Most Wanted. Abilities about damage dealt to you (Vengeful Pharaoh, Sun Droplet, Darien, King of
Kjeldor) differ only when players have different ranges.

#### 84. `each-player-shared-damage-counted-once`

**Question.** Imagine a card saying "For each player, this spell deals 1 damage to each creature, then
that player gains life equal to the damage dealt this way". Three players' parts each deal 1 damage to
the same Craw Wurm at the same time. The Wurm is dealt 3 damage in all. How much did each player's part
deal? And if the damage is more than lethal, whose part dealt the excess? No printed card asks this.

**The engine now.** The damage is shared out.
- Each part counts the damage it set out to deal: 1 each for the Craw Wurm, 3 in total.
- If something increased the damage, the extra counts for the first player in turn order.
- If some was prevented, it comes off the last players in turn order.
- Excess damage counts once. Three parts of 3 damage to a Grizzly Bears deal 9 to a creature with
  toughness 2, so the excess is 7 in total.

**The alternatives.**
- Every part counts all of it (what the engine did before): 3 each and 9 in total for the Wurm, and 21
  excess for the Bears.
- The first player's part gets the whole amount and the others get none.
- Share out prevented damage some other way, for example in proportion, or taking it from the first
  players.

**Rules.**

> CR 608.2f: "Some spells and abilities include actions taken on multiple players and/or objects. In most cases, each such action is processed simultaneously."
>
> CR 608.2c: "Don’t just apply effects step by step without thinking in these cases—read the whole text and apply the rules of English to the text."
>
> CR 120.4b: "Second, damage is dealt, as modified by replacement and prevention effects that interact with damage."
>
> CR 120.10: "Some triggered abilities check whether a permanent has been dealt excess damage. These abilities check after the permanent has been dealt damage by one or more sources. If those sources together dealt an amount of damage to a creature greater than lethal damage, excess damage equal to the difference was dealt to that creature."

Two rules the entry doesn't cite are the nearest guides to the sharing itself. The first is the
turn-order rule. The second is about a prevention shield facing damage from several sources, and there
the damaged player or the permanent's controller chooses:

> CR 101.4: "If multiple players would make choices and/or take actions at the same time, the active player (the player whose turn it is) makes any choices required, then the next player in turn order (usually the player seated to the active player’s left) makes any choices required, followed by the remaining nonactive players in turn order. Then the actions happen simultaneously."
>
> CR 615.7: "If damage would be dealt to the shielded permanent or player by two or more applicable sources at the same time, the player or the controller of the permanent chooses which damage the shield prevents."

**Rulings.** Craw Wurm and Grizzly Bears, the cards in the entry's examples, have none. A search for
rulings on "the same source", "a single source" and "excess damage" found nothing about dividing one
source's damage among players' parts. One supports measuring excess damage once per creature:

> Aegar, the Freezing Flame (2021-02-05): "A creature has been dealt excess damage if one or more sources deal more damage to it than the minimum amount of damage required to be lethal damage. In most cases, this means damage greater than its toughness, but consider the damage already dealt to it that turn."

**Recommendation: keep. Confidence: medium.** The total is the important part, and the engine gets it
right: the Wurm was dealt 3 damage, so the parts must add up to 3, not 9. Crediting each part with the
damage it set out to deal is the natural reading of "dealt this way". Who gets the extra or loses the
prevented damage is arbitrary, and turn order is a fair tie-break. The best argument against is 615.7:
one could let the creature's controller choose which part's damage was prevented.

**Cards affected.** No printed card reaches this. A search of the Oracle texts, the December data
included, found no card where two players' parts damage the same thing and then count the damage.

#### 85. `battle-attackers-blockable-by-the-protectors-team`

**This is a conflict between a ruling and the CR**, so under your standing policy it is flagged here
and not settled.

**Question.** In a Two-Headed Giant game, an opposing player controls Invasion of Azgol, and your
teammate is its protector. An opposing creature attacks the battle. Can you block it with one of your
creatures, or can only your teammate's creatures block it?

> Oracle, Invasion of Azgol: "(As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)"

**The engine now.** You can block it. In games where a team takes its turn together (Two-Headed Giant,
and the team facing the archenemy in Archenemy), any creature of the defending team can block. In all
other games only the protector's creatures can.

**The alternative.** Only the protector's creatures can block, in every game. You could still block
creatures attacking your teammate or your teammate's planeswalkers, but not those attacking the battle.

**The case for letting teammates block.** The combat rules for shared team turns say it in so many
words:

> CR 805.10: "The shared team turns option uses different combat rules than other multiplayer options."
>
> CR 805.10d: "As the declare blockers step begins, the defending team declares blockers. Creatures controlled by the defending players can block creatures attacking any player on the defending team, attacking a planeswalker controlled by one of those players, or a battle protected by one of those players. The defending team has one combined block, and that set of blocking creatures must be legal as a whole. See rule 509.1."
>
> CR 810.7: "The Two-Headed Giant variant uses the combat rules for the shared team turns option (see rule 805.10). This is a change from previous rules."
>
> CR 805.1: "Some multiplayer games between teams use the shared team turns option. It’s always used in the Two-Headed Giant variant (see rule 810) and the Archenemy casual variant (see rule 904)."

The ordinary multiplayer rule limits blocks in the same way for players, planeswalkers and battles:

> CR 802.4a: "A defending player can block only with creatures they control. Those creatures can block only creatures attacking that player, a planeswalker that player controls, or a battle that player protects."

805.10d plainly lifts that limit for players and planeswalkers, and it lists battles in the same
sentence. Archenemy uses both sets of rules at once, so 805.10d has to win over 802.4a there (the entry
doesn't make this point):

> CR 904.2: "The attack multiple players option (see rule 802) and the shared team turns option (see rule 805) are used; no other multiplayer options are used."

The entry also reports, from archived rules texts not
re-checked for this brief, that battles were added to 805.10d in the same update that created them, with no
exception.

One ruling the entry lacks shows how shared team turns change blocking. It is older than battles:

> Azure Fleet Admiral (2020-11-10): "Azure Fleet Admiral's last ability normally means that it can't be blocked while attacking the monarch or a planeswalker the monarch controls. In some variants with shared team turns, such as Two-Headed Giant, creatures controlled by the monarch's teammate can block Azure Fleet Admiral, even if it's attacking the monarch."

**The case for the protector only.** The battle rule has no exception for teams, and says "can't":

> CR 310.9c: "A battle’s protector may block creatures attacking that battle with creatures they control. Creatures controlled by other players can’t block those attackers."
>
> CR 509.1a: "For each of the chosen creatures, the defending player chooses one creature for it to block that’s attacking that player, a planeswalker they control, or a battle they protect."
>
> CR 310.9d: "If a battle’s protector is a different player than its controller, all rules and effects that refer to the “defending player” relative to a battle that is being attacked refer to that battle’s protector rather than its controller. See rule 508.5."

The Siege ruling, which is attached to 35 cards, agrees:

> Invasion of Azgol (2023-04-14): "Only creatures controlled by a battle’s protector can block creatures that are attacking that battle. This means a Siege’s controller can never assign creatures to block for it."

A judge could add the rule that "can't" beats "can", although it speaks of an effect that says "can't",
not of two rules that disagree:

> CR 101.2: "When a rule or effect allows or directs something to happen, and another effect states that it can’t happen, the “can’t” effect takes precedence."

Other rulings: I also searched the rulings on Sieges and on Two-Headed Giant blocking, December data
included. None puts a battle and a teammate together.

**Recommendation: close call, lean keep. Confidence: low.** 805.10d is the more specific rule. It
exists to replace the normal blocking rules for teams, and it names battles outright. The ruling's
stated point is its second sentence, that a Siege's controller can't block for it. That stays true
either way, because the protector is always an opponent of the controller. The best argument against is
that the ruling's first sentence and 310.9c are both flat statements with no exception. If you keep,
the ruling should be recorded as conflicting with 805.10d in team games. If you switch, 805.10d's words
about battles would do very little.

The independent reference for combat also lets teammates block.

**Cards affected.** All the Sieges, but only in Two-Headed Giant, Archenemy and other games with shared
team turns.

#### 86. `losing-zero-life-is-no-event`

**Question.** You cast Exsanguinate with X = 0 while you control Exquisite Blood. Each opponent "loses 0
life". Does Exquisite Blood trigger? The same question arises when a player pays 0 life (Toxic Deluge
with X = 0) or when a life total is set to the number it already is.

> Oracle, Exsanguinate: "Each opponent loses X life. You gain life equal to the life lost this way."
>
> Oracle, Exquisite Blood: "Whenever an opponent loses life, you gain that much life."
>
> Oracle, Toxic Deluge: "As an additional cost to cast this spell, pay X life. / All creatures get -X/-X until end of turn."
>
> Oracle, Vengeful Warchief: "Whenever you lose life for the first time each turn, put a +1/+1 counter on this creature. (Damage causes loss of life.)"

**The engine now.** Nothing happened, so nothing triggers and nothing is replaced. Paying 0 life is
always allowed, but it doesn't count as losing or paying life for triggers.

**The alternative.** Losing 0 life is a real event. Exquisite Blood would trigger and gain you 0 life.
The visible change is on cards that don't care how much was lost: casting Toxic Deluge with X = 0 would
put a +1/+1 counter on your Vengeful Warchief.

**Rules.** The CR covers gaining 0 life and dealing 0 damage, but not losing 0 life:

> CR 119.9: "If a player gains 0 life, no life gain event has occurred, and these abilities won’t trigger."
>
> CR 119.10: "If a player gains 0 life, no life gain event would occur, and these effects won’t apply."
>
> CR 120.8: "If a source would deal 0 damage, it does not deal damage at all. That means abilities that trigger on damage being dealt won’t trigger."
>
> CR 119.3: "If an effect causes a player to gain life or lose life, that player’s life total is adjusted accordingly."
>
> CR 119.4: "If a player pays life, the payment is subtracted from their life total; in other words, the player loses that much life."
>
> CR 119.4b: "Players can always pay 0 life, no matter what their (or their team’s) life total is, and even if an effect says players can’t pay life."
>
> CR 119.5: "If an effect sets a player’s life total to a specific number, the player gains or loses the necessary amount of life to end up with the new total."
>
> CR 119.8: "In addition, a cost that involves having that player pay life can’t be paid."

A Two-Headed Giant rule the entry doesn't cite comes closest to an answer. When a team can't lose life,
its players may still pay 0 life, so paying 0 life isn't losing life:

> CR 810.9h: "If an effect says that a player can’t lose life, no player on that player’s team can lose life or pay any amount of life other than 0."

**Rulings.** The entry says that rulings call this losing "no life":

> Parting Thoughts (2016-11-08): "Parting Thoughts can target a creature without any counters on it. You’ll lose no life and draw no cards."
>
> Netherborn Altar (2020-04-17): "Putting a soul counter onto Netherborn Altar is part of the cost to activate its ability, and counting the number of soul counters is done as the ability resolves. Players may take actions between those times to change the number of soul counters, perhaps by removing them all so that you lose no life."
>
> Disemvowel (2022-10-07): "If the creature’s name doesn’t have an A, E, I, O, U, or Y, its controller loses no life. Some languages are going to have an easier time with this than others."

It missed several. The first comes closest to answering the question, for a card whose X is 0. The last
three show that a player can pay 0 life even when they can't pay life or their life total can't change:

> Essence Harvest (2012-05-01): "The value of X is determined when Essence Harvest resolves. If you control no creatures that time, no life will be lost or gained."
>
> War Room (2020-11-10): "If your commander has no colors in its color identity, you pay no life to activate War Room's last ability."
>
> Platinum Emperion (2018-12-07): "You can’t pay a cost that includes the payment of any amount of life other than 0 life. However, you can choose to be dealt damage, even though that damage won’t result in your life total changing."
>
> Karn's Sylex (2022-09-09): "Players may always pay 0 life, even if an effect says they can’t pay life."
>
> Abyssal Persecutor (2017-11-17): "Even though your opponents can't lose the game, a player can't pay an amount of life that's greater than their life total. If a player's life total is 0 or less, that player can't pay life at all, with one exception: a player may always pay 0 life."

The entry's two rulings about what does count as losing life:

> Exquisite Blood (2012-05-01): "Damage dealt to an opponent usually causes that opponent to lose life. An opponent paying life also causes loss of life."
>
> Toxic Deluge (2020-08-07): "If you cast Toxic Deluge without paying its mana cost, you'll still choose a value for X and pay X life. This is because it doesn't have {X} in its mana cost."

One old ruling uses the other wording, though it only lists the possible outcomes:

> Necra Sanctuary (2004-10-04): "It can make a player lose 0, 1, or 3 life, but never 4."

Other rulings: Exsanguinate's is about losing more life than you have. Exquisite Blood's first and Toxic
Deluge's first are about other things.

**Recommendation: keep. Confidence: high.** The CR says that 0 is no event for life gain and for damage,
and nothing suggests that life loss is different. Essence Harvest's ruling says "no life will be lost"
when X is 0, and 810.9h separates paying 0 life from losing life. The best argument against is literal:
119.9 and 119.10 state the rule for gaining life only, and no matching rule was written for losing it.

**Cards affected.** Every "loses X life" effect and every payment of X life when X is 0, together with
cards that watch for life loss (Exquisite Blood, Vengeful Warchief, Vilis, Broker of Blood) or for
paying life (Font of Agonies).

### Replacement and prevention (rows 87–94)

#### 87. `as-enters-choices-that-move-nothing-may-take-leaving-objects`

**Question.** Eerie Ultimatum returns Phylactery Lich and Thunder-Thrash Elder to the battlefield
together, and the Elder devours your Ornithopter (a 0/2 artifact creature). Two questions follow.
- Can the Lich put its counter on that Ornithopter, which is leaving as the Lich enters?
- If Sutured Ghoul came back too, could it exile a creature card that the Elder has just devoured?

> Oracle, Phylactery Lich: "As this creature enters, put a phylactery counter on an artifact you control. / When you control no permanents with phylactery counters on them, sacrifice this creature."
>
> Oracle, Thunder-Thrash Elder: "Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with three times that many +1/+1 counters on it.)"
>
> Oracle, Sutured Ghoul: "As this creature enters, exile any number of creature cards from your graveyard. / Sutured Ghoul's power is equal to the total power of the exiled cards and its toughness is equal to their total toughness."
>
> Oracle, Eerie Ultimatum: "Return any number of permanent cards with different names from your graveyard to the battlefield."

**The engine now.** The Lich can choose the Ornithopter, because putting a counter on something doesn't
move it. The Ghoul can't choose the devoured creature, because that choice would move the card a second
time. An object that is entering at the same time can't be chosen for either.

**The alternatives.**
- Bar leaving objects from every "as this enters" choice. The Lich couldn't choose the Ornithopter; it
  would have to choose another artifact, or none.
- Bar devoured creatures only from other devour choices. The Ghoul could then exile the creature card
  that the Elder devoured and add its power and toughness.

**Rules.**

> CR 614.13a: "While applying an effect that modifies how a permanent enters the battlefield, you may have to choose a number of objects that will also change zones. You can’t choose the object that will become that permanent or any other object entering or leaving any zone at the same time that object is entering."
>
> CR 614.13a: "Sutured Ghoul says, in part, “As this creature enters, exile any number of creature cards from your graveyard.” If Sutured Ghoul and Runeclaw Bear enter the battlefield from your graveyard at the same time, you can’t choose to exile either of them when applying Sutured Ghoul’s replacement effect."
>
> CR 614.13a: "Jund (a plane card) says, “Whenever a player casts a black, red, or green creature spell, it gains devour 5.” A player controls Runeclaw Bear and casts Thunder-Thrash Elder, a red creature spell with devour 3. As Thunder-Thrash Elder enters the battlefield, its controller can choose to sacrifice Runeclaw Bear when applying the devour 3 effect or when applying the devour 5 effect, but not both."

The words "or leaving any zone" are new in the November 2026 CR. The September 2026 text barred only
objects "entering the battlefield at the same time". It also had a separate rule, now folded into this
one, that the same object can't be chosen to change zones more than once.

A rule the entry doesn't cite supports treating a devoured creature as leaving at the same time. Devour
is an "as this enters" ability, and the effect of such an ability is part of the entering event:

> CR 603.6d: "Some permanents have text that reads “[This permanent] enters with . . . ,” “As [this permanent] enters . . . ,” “[This permanent] enters as . . . ,” or “[This permanent] enters tapped.” Such text is a static ability—not a triggered ability—whose effect occurs as part of the event that puts the permanent onto the battlefield."

**Rulings.** No ruling speaks of an object that is leaving at the same time. These are about objects
that are entering, and about devouring the same creature twice:

> Phylactery Lich (2018-07-13): "If Phylactery Lich and an artifact are entering the battlefield under your control at the same time, you can’t put a phylactery counter on that artifact. You must choose an artifact you control that’s already on the battlefield."
>
> Thunder-Thrash Elder (2008-10-01): "If multiple creatures with devour are entering under your control at the same time, you may use each one's devour ability. A creature you already control can be devoured by only one of them, however. (In other words, you can't sacrifice the same creature to satisfy multiple devour abilities.) All creatures devoured this way are sacrificed at the same time."
>
> Thunder-Thrash Elder (2008-10-01): "You may sacrifice only creatures that are already on the battlefield. If a creature with devour and another creature are entering under your control at the same time, the creature with devour can't devour that other creature. The creature with devour also can't devour itself."

Two more that the entry lacks:

> Sutured Ghoul (2011-09-22): "You can't have Sutured Ghoul exile itself, even if it's entering from your graveyard."
>
> Jund (2012-06-01): "If the creature spell already has devour, you may sacrifice creatures using either ability. Each creature you sacrifice counts for only one devour ability. Under most circumstances, you'll pick the devour ability that gives the greatest number of +1/+1 counters."

Other rulings: Phylactery Lich's other four are about having no artifact, its last ability and not
targeting. Sutured Ghoul's other two are about its power and toughness. Many cards that enter as a copy
or attached to something have rulings with the same "already on the battlefield" test.

**Recommendation: keep. Confidence: medium.** The rule is introduced as being about choosing "objects
that will also change zones", and a counter moves nothing. The Lich's ruling asks for an artifact
"already on the battlefield", and the Ornithopter is one. For the Ghoul, 603.6d and the new words in
614.13a point clearly at "no". The best argument against is that 614.13a's second sentence, read by
itself, bars any object leaving at that time. Little is at stake for the Lich: the counter leaves with
the Ornithopter, so choosing it is almost always a mistake.

**Cards affected.** Phylactery Lich and other permanents that choose something as they enter, but only
when they enter together with a devour creature or in an event that also removes objects; Sutured Ghoul
and similar cards entering together with a devour creature. The entry's example of Warp World doesn't
fit: that card shuffles the old permanents away before the new ones enter.

#### 88. `first-draw-in-draw-step-is-a-card-drawn`

**Question.** Your opponent controls Platinum Angel, so they can't lose, and their library is empty. In
their draw step they try to draw and get nothing. Then Howling Mine tells them to draw again. You control
Notion Thief. Is this second draw "the first one they draw" in the step, or did the failed draw use that
up?

> Oracle, Notion Thief: "If an opponent would draw a card except the first one they draw in each of their draw steps, instead that player skips that draw and you draw a card."
>
> Oracle, Platinum Angel: "Flying / You can't lose the game and your opponents can't win the game."
>
> Oracle, Howling Mine: "At the beginning of each player's draw step, if this artifact is untapped, that player draws an additional card."

**The engine now.** The failed draw doesn't count, because no card was drawn. The Howling Mine draw is
still "the first one", so Notion Thief leaves it alone and you draw nothing. That stays true for every
later attempt in the step.

**The alternative.** The failed draw counts as the first. Notion Thief then replaces the Howling Mine
draw, and you draw a card.

**Rules.**

> CR 121.1: "A player draws a card by putting the top card of their library into their hand. This is done as a turn-based action during each player’s draw step."
>
> CR 121.4: "A player who attempts to draw a card from a library with no cards in it loses the game the next time a player would receive priority."
>
> CR 504.1: "First, the active player draws a card. This turn-based action doesn’t use the stack."
>
> CR 614.11: "Some effects replace card draws. These effects are applied even if no cards could be drawn because there are no cards in the affected player’s library."
>
> CR 121.6a: "An effect that replaces a card draw is applied even if no cards could be drawn because there are no cards in the affected player’s library."

The last two favor the alternative a little: the rules treat a draw from an empty library as something
that effects can replace.

**Rulings.** None speaks of an empty library with this wording. Notion Thief's three rulings don't
address it:

> Notion Thief (2018-03-16): "If an opponent is instructed to draw a card then discard a card, and Notion Thief causes you to draw a card instead, that opponent still discards a card. The same is true of any other actions that opponent is instructed to do."
>
> Notion Thief (2018-03-16): "If two or more players each control a Notion Thief and a player would draw a card other than the first one in their draw step, that player chooses one of the applicable Notion Thief effects to apply. Then the player whose Notion Thief's effect was chosen repeats this process among the remaining Notion Thief effects, and so on, until there are no more possible such effects to apply. Each effect can be applied to the card draw only once this way."
>
> Notion Thief (2018-03-16): "The above procedure means that if each player in a two-player game controls a Notion Thief and one would draw a card, it really will be that player who draws a card."

The entry lacks a ruling on a card with the same wording, and read literally it favors the alternative.
The failed draw was the "normal card draw", so the Howling Mine draw would be one of the "other draws":

> Chains of Mephistopheles (2007-09-16): "A player’s normal card draw on their turn is exempt from this effect. All other draws will be affected."

It also lacks two rulings that count draws the engine's way, by what was really drawn. They are about a
replaced draw, not a failed one:

> Narset, Parter of Veils (2019-05-03): "Replacement effects (such as that of Underrealm Lich or the first ability of Jace, Wielder of Mysteries) can't be used to replace draws that Narset disallows. However, if an opponent's first draw is replaced (by Underrealm Lich's ability, for example), that draw didn't happen and Narset won't stop the next draw (which may also be replaced by Underrealm Lich's ability)."
>
> Leovold, Emissary of Trest (2018-12-07): "Replacement effects (such as that of dredge or Laboratory Maniac’s ability) can’t be used to replace draws that Leovold disallows. However, if an opponent’s first draw is replaced (by a dredge ability, for example), that draw didn’t happen and Leovold won’t stop the next draw."

Other rulings: those of the other cards with this wording (Hullbreacher, Alhammarret's Archive, Bard,
King of Dale, Magus of the Chains) are about several copies, ordering effects and drawing one card at a
time.

**Recommendation: keep. Confidence: medium.** "The first one they draw" means the first card they draw,
and 121.1 defines drawing as putting a card into your hand. The rules call the empty-library case an
attempt. Some cards with this wording trigger on the draw itself, such as Orcish Bowmasters: "whenever
an opponent draws a card except the first one they draw". There, counting an attempt would make the
first card really drawn count as the second. The best argument against is the Chains of Mephistopheles
ruling, but it describes the ordinary case and doesn't consider an empty library.

The independent reference for replacement effects reads it the other way: there, the failed draw counts as
the first.

**Cards affected.** Notion Thief, Hullbreacher, Orcish Bowmasters, Alhammarret's Archive, Teferi's
Ageless Insight, Chains of Mephistopheles, Xyris, the Writhing Storm, Leela, Sevateem Warrior and Bard,
King of Dale, plus Reed Richards, Smartest Man, which the entry doesn't name. It matters only when a
player with an empty library stays in the game, or draws twice before losing.

#### 89. `zone-change-to-battlefield-as-it-would-exist`

**Question.** Your opponent controls Land Equilibrium. You control at least as many lands as they do,
and you play Valakut Awakening as its land side, Valakut Stoneforge. In your hand the card is only
its front side, an instant. Are you "putting a land onto the battlefield"?

> Oracle, Land Equilibrium: "If an opponent who controls at least as many lands as you do would put a land onto the battlefield, that player instead puts that land onto the battlefield then sacrifices a land of their choice."
>
> Oracle, Valakut Stoneforge: "This land enters tapped."

**The engine now.** Yes. The card is judged as the permanent it would be on the battlefield, a land,
so you sacrifice a land. Conditions about where the card comes from ("from a graveyard", "wasn't
cast") are still checked where it is.

**The alternative.** Judge the card where it is. Valakut Awakening is an instant in your hand, so
Land Equilibrium wouldn't apply and you would sacrifice nothing. (The engine did this before Dec 3.)

**Rules.** 614.12 gives the method, but it is written for effects that change how a permanent enters.
Land Equilibrium replaces the whole action, which is why the entry is provisional.

> CR 614.12: "To determine which replacement effects apply and how they apply, check the characteristics of the permanent as it would exist on the battlefield, taking into account replacement effects that have already modified how it enters the battlefield (see rule 616.1), continuous effects from the permanent’s own static abilities that would apply to it once it’s on the battlefield, and continuous effects that already exist and would apply to the permanent."
>
> CR 712.6a: "While a double-faced card is outside the game or in a zone other than the battlefield or stack, it has only the characteristics of its front face."
>
> CR 712.9: "A player playing a modal double-faced card or a copy of a modal double-faced card as a land chooses one of its faces that’s a land before putting it onto the battlefield. It enters the battlefield with that face up."

The entry doesn't cite this rule, which uses the same method for effects that stop a permanent from
entering at all:

> CR 614.17d: "Some “can’t” effects modify how a permanent enters the battlefield or whether it can enter the battlefield. ... To determine which “can’t” effects apply, check the characteristics of the permanent as it would exist on the battlefield"

**Rulings.** Containment Priest replaces entering with something else, as Land Equilibrium does:

> Containment Priest (2021-03-19): "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled. Conversely, if a creature card wasn't cast and is entering the battlefield as a noncreature permanent (for example, Heliod, Sun-Crowned with insufficient devotion), it won't be exiled."
>
> Land Equilibrium (2009-10-01): "This effect applies no matter how the land would enter: because an opponent plays it, or because a spell or ability allows that opponent to put it onto the battlefield. Note that it doesn't matter under whose control the land enters. If the opponent would put the land onto the battlefield under someone else's control (as a result of Yavimaya Dryad's ability, for example), that opponent will still have to sacrifice a land."
>
> Land Equilibrium (2009-10-01): "If an opponent puts a land onto the battlefield under their own control, they may sacrifice that same land. The player won't be able to tap that land for mana before sacrificing it."
>
> Land Equilibrium (2009-10-01): "If a land that would enter has its own "If [this land] would enter" replacement effect, the player who will control that land chooses which replacement effect to apply. After applying one, if the other one would still be applicable, it's then applied."
>
> Valakut Awakening (2020-09-25): "To determine whether it is legal to play a modal double-faced card, consider only the characteristics of the face you're playing and ignore the other face's characteristics."
>
> Valakut Awakening (2020-09-25): "If an effect allows you to play a land or cast a spell from among a group of cards, you may play or cast a modal double-faced card with any face that fits the criteria of that effect."
>
> Valakut Awakening (2020-09-25): "If an effect puts a double-faced card onto the battlefield, it enters with its front face up. If that front face can't be put onto the battlefield, it doesn't enter the battlefield."
>
> Heliod, Sun-Crowned (2020-01-24): "As a God enters the battlefield, your devotion to its color will determine whether any replacement effects that affect creatures entering the battlefield apply to that God. Because replacement effects are considered before the God is on the battlefield, the mana symbols in its mana cost won't be counted when determining this."
>
> Heliod, Sun-Crowned (2020-01-24): "The type-changing ability that can make a God not be a creature functions only on the battlefield. It's always a creature card in other zones, regardless of your devotion to its color. It's always a creature spell while it's on the stack."

The entry misses Primeval Spawn, another "If ... would enter ..., exile it instead" card. Its
rulings judge the permanent as it would exist, under a static effect and as a copy (the entry says
that copies have no ruling):

> Primeval Spawn (2022-09-09): "If an effect from a static ability would remove all abilities from Primeval Spawn if it were on the battlefield (such as that of Humility), then its first ability won’t cause it to be exiled. It will enter the battlefield as normal."
>
> Primeval Spawn (2022-09-09): "If an effect causes a card to enter the battlefield as a copy of Primeval Spawn and that permanent wasn’t cast or no mana was spent to cast it, that card will be exiled instead of entering the battlefield."
>
> Primeval Spawn (2022-09-09): "Conversely, if an effect would cause Primeval Spawn to enter the battlefield as a copy of another permanent, it will enter the battlefield as a copy of that permanent whether or not it was cast or mana was spent to cast it."

Other rulings: Valakut Awakening's others are about its own text, names, color identity and mana
value; Containment Priest's are about what was cast and what enters with it; Heliod's are about
devotion, lifelink and its other abilities.

**Recommendation: keep. Confidence: high.** Two cards with "would enter ... instead" effects have
rulings that use this method. 712.9 also says you choose the land face before you put the card onto
the battlefield, so what you put there is a land. The best argument against is that "would put a
land" describes your action, not the permanent. But Land Equilibrium's own ruling says it applies
"no matter how the land would enter: because an opponent plays it".

**Cards affected.** Land Equilibrium, with double-faced cards played as lands and with cards that
become or stop being lands as they enter (a land put onto the battlefield face down is a 2/2
creature, so it wouldn't count; no ruling covers that case).

#### 90. `land-played-this-way-enters-tapped-is-ordered`

**Question.** Lightstall Inquisitor exiled Heart of Yavimaya from your hand, and you play it from
exile. The Inquisitor says it enters tapped. The Heart's own text replaces its entering with
"sacrifice a Forest instead. If you do, put this land onto the battlefield." Do you choose the order
of the two effects? And does the Heart end up tapped?

> Oracle, Lightstall Inquisitor: "When this creature enters, each opponent exiles a card from their hand and may play that card for as long as it remains exiled. Each spell cast this way costs {1} more to cast. Each land played this way enters tapped."
>
> Oracle, Heart of Yavimaya: "If this land would enter, sacrifice a Forest instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard."

**The engine now.** Both are replacement effects and you choose the order.

- "Enters tapped" first: the Heart's effect then replaces that event with its own. The tapped effect
  has had its one chance, so the Heart enters untapped.
- The Heart's effect first: the tapped effect then applies to the land it puts onto the battlefield.
  The Heart enters tapped.

It works the same way with "Lands you control enter untapped" (Spelunking): you choose.

**The alternatives.** (A) "Enters tapped" is part of the permission and follows the land wherever it
ends up: the Heart is always tapped. (B) It is part of the original land play only (the engine
before): the Heart is always untapped, and Spelunking always untaps such a land.

**Rules.**

> CR 614.1d: "Continuous effects that read “[This permanent] enters . . .” or “[Objects] enter [the battlefield] . . .” are replacement effects."
>
> CR 614.5: "A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events that may replace that event."
>
> CR 614.6: "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities."
>
> CR 614.12: "Some replacement effects modify how a permanent enters the battlefield. (See rules 614.1c–d.) Such effects may come from the permanent itself if they affect only that permanent (as opposed to a general subset of permanents that includes it). They may also come from other sources."
>
> CR 616.1: "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the affected object’s controller (or its owner if it has no controller) or the affected player chooses one to apply, following the steps listed below."
>
> CR 616.1e: "Any of the applicable replacement and/or prevention effects may be chosen."
>
> CR 616.1f: "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply."
>
> CR 616.2: "A replacement or prevention effect can become applicable to an event as the result of another replacement or prevention effect that modifies the event."

**Rulings.** Land Equilibrium's ruling is about the same kind of land, with another effect:

> Land Equilibrium (2009-10-01): "If a land that would enter has its own "If [this land] would enter" replacement effect, the player who will control that land chooses which replacement effect to apply. After applying one, if the other one would still be applicable, it's then applied."
>
> Heart of Yavimaya (2004-10-04): "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
>
> Spelunking (2023-11-10): "If a land has an ability that says it enters the battlefield tapped, you choose the order in which that ability's effect and Spelunking's effect apply. This means you can choose to have the land enter tapped or untapped. If a land you control is simply put onto the battlefield tapped without a replacement effect being applied, it always enters untapped if you control Spelunking."

The entry misses Archelos's ruling. It is closer than Spelunking's, because it covers a tapped effect
from any source, not only the land's own ability:

> Archelos, Lagoon Mystic (2020-11-10): "If another replacement effect says that a permanent enters the battlefield tapped while Archelos is untapped, the entering permanent's controller chooses whether the permanent enters tapped or untapped. If a permanent is simply put onto the battlefield tapped without a replacement effect being applied, it always enters untapped if Archelos is untapped."

Other rulings: Lightstall Inquisitor's one ruling is about timing, Spelunking's other about entering
at the same time as a land. None of Kaldring's (Jorn, God of Winter's back side) is about the land
entering tapped; the closest says you play the card later in the turn, not as the ability resolves.

**Recommendation: keep. Confidence: medium.** The wording "each land ... enters tapped" is what
614.1d calls a replacement effect, and the rulings let the land's player order such effects. That
part is nearly certain. Less certain is that choosing "tapped" first lets the Heart enter untapped:
one can argue that the change should survive. But the Heart's effect sets up a new event, "put this
land onto the battlefield", which doesn't mention tapped, and 614.5 gives the first effect no second
chance. This row also depends on row 103 (`land-play-replaced-by-its-own-instead-is-played`): if you
switch that one, the Heart wasn't "played this way" once its own effect puts it down, and it always
enters untapped.

**Cards affected.** Lightstall Inquisitor and Kaldring, the Rimestaff ("If you do, it enters tapped"),
with Heart of Yavimaya, Lotus Vale, Scorched Ruins and the five similar lands, and with Spelunking,
Archelos and other "enter untapped" effects.

#### 91. `dig-chosen-then-rest-separate-moves`

**Question.** Many cards look at some cards, then "put one [somewhere] and the rest [somewhere else]".
Do all the cards move at the same time, or the chosen card first and then the rest? With Underrealm
Lich you'd rarely notice. It shows when the chosen card enters the battlefield. You cast Animal
Magnetism and the opponent chooses Dryad Militant; the rest include an instant.

> Oracle, Underrealm Lich: "If you would draw a card, instead look at the top three cards of your library, then put one into your hand and the rest into your graveyard."
>
> Oracle, Animal Magnetism: "Reveal the top five cards of your library. An opponent chooses a creature card from among them. Put that card onto the battlefield and the rest into your graveyard."
>
> Oracle, Dryad Militant: "If an instant or sorcery card would be put into a graveyard from anywhere, exile it instead."

**The engine now.** Two moves, in the order written. Dryad Militant is on the battlefield before the
rest move, so the instant is exiled. (This example is this brief's reading of the engine's two steps;
it wasn't run.)

**The alternative.** One simultaneous move. Dryad Militant isn't on the battlefield yet when the
instant moves, and a replacement effect must exist before the event (614.4), so the instant goes to
the graveyard.

**Rules.**

> CR 608.2c: "The controller of the spell or ability follows its instructions in the order written."
>
> CR 608.2e: "Some spells and abilities have multiple steps or actions, denoted by separate sentences or clauses, that involve multiple players. In these cases, the choices for the first action are made in APNAP order, and then the first action is processed simultaneously. Then the choices for the second action are made in APNAP order, and then that action is processed simultaneously, and so on."
>
> CR 608.2f: "Some spells and abilities include actions taken on multiple players and/or objects. In most cases, each such action is processed simultaneously."
>
> CR 614.4: "Replacement effects must exist before the appropriate event occurs"
>
> CR 701.62a: "“Manifest dread” means “Look at the top two cards of your library. Manifest one of them, then put the cards you looked at that were not manifested this way into your graveyard.”"

**Rulings.** The entry says that no ruling tells whether the moves happen at the same time. It
misses one that does. Collision of Realms uses the same words:

> Oracle, Collision of Realms: "Each player who shuffled a nontoken creature into their library this way reveals cards from the top of their library until they reveal a creature card, then puts that card onto the battlefield and the rest on the bottom of their library in a random order."
>
> Collision of Realms (2022-02-18): "Then all creature cards revealed this way enter the battlefield at the same time. Then all other cards are put on the bottom of their owners' libraries."

The rulings the entry quotes list the moves one after another without saying more:

> Underrealm Lich (2018-10-05): "This means that if you're drawing two cards, you'll look at the top three cards of your library, put one into your hand, put the other two into your graveyard, and then repeat the process with the next three cards in your library."
>
> Forbidden Alchemy (2011-09-22): "If you have fewer than four cards in your library, you'll look at all the cards there and put one into your hand and the rest into your graveyard."
>
> Strategic Planning (2009-10-01): "If there are fewer than three cards in your library, you look at all of them, put one of them into your hand, and put the rest into your graveyard."

Other rulings: Underrealm Lich's two others are about its last ability and small libraries; Forbidden
Alchemy's are about flashback.

**Recommendation: keep. Confidence: high.** Collision of Realms has "puts that card onto the
battlefield and the rest on the bottom", and its ruling makes that two steps joined by "Then". The
best argument against: that card involves several players, so 608.2e applies to it directly, while
with one player "and" could join one action. Manifest dread also shows that the rules write "then"
when they want an order. But it would be odd for the same words to mean two steps for several players
and one step for one.

**Cards affected.** About 150 cards. The result changes only in rare cases: when the chosen card
enters the battlefield and replaces where the others go, or for an ability that counts cards leaving
a library as one group. (The entry names only the second case. No card with it turned up in this
brief's search, so the first is the one that matters.)

#### 92. `life-floor-counts-life-gained-in-the-same-damage-event`

**Question.** You control Worship and a creature, and you're at 3 life. In one combat damage step you
take 6 damage and your lifelink creature deals 2. Does Worship look at your life total after
everything in that step (3 − 6 + 2 = −1), or only at the loss (3 − 6)?

> Oracle, Worship: "If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead."

**The engine now.** Everything in the damage event counts. The event would leave you at −1, so Worship
makes it 1: you end at 1. At 2 life, losing 5 and gaining 5 leaves you at 2, and Worship does nothing.

**The alternative.** Only the loss counts. Worship stops the loss at 1, and the lifelink gain comes on
top: you end at 3 in the first case and at 6 in the second.

**Rules.** The CR answers this with Worship itself. The entry cites 120.4d but not its example, which
is the second case above:

> CR 120.4d: "The defending player controls a creature and Worship, an enchantment that says “If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead.” That player is at 2 life, and is being attacked by two unblocked 5/5 creatures. The player casts Awe Strike, which says “The next time target creature would deal damage this turn, prevent that damage. You gain life equal to the damage prevented this way,” targeting one of the attackers. The damage event starts out as [10 damage is dealt to the defending player]. Awe Strike’s effect is applied, so the damage event becomes [5 damage is dealt to the defending player, the defending player gains 5 life]. That’s processed into its results, so the damage event is now [the defending player loses 5 life, the defending player gains 5 life]. Worship’s effect sees that the damage event would not reduce the player’s life total to less than 1, so Worship’s effect is not applied. Then the damage event occurs."
>
> CR 120.3a: "Damage dealt to a player by a source without infect causes that player to lose that much life."
>
> CR 120.3f: "Damage dealt by a source with lifelink causes that source’s controller to gain that much life, in addition to the damage’s other results."
>
> CR 120.4c: "Third, damage that’s been dealt is processed into its results, as modified by replacement effects that interact with those results (such as life loss or counters)."
>
> CR 120.4d: "Finally, the damage event occurs."
>
> CR 510.2: "Second, all combat damage that’s been assigned is dealt simultaneously."

**Rulings.** The entry's cards say how the effect works, not what happens to life gained at the same
time:

> Worship (2004-10-04): "It reduces your life total to 1, not the damage to 1."
>
> Worship (2004-10-04): "Worship does not prevent damage. It causes some damage to be unable to lower your life total. So any damage rendered useless by Worship was still dealt and is counted by effects that track the amount of damage done to a player. In addition, Worship does not prevent loss of life, so loss of life bypasses Worship."
>
> Fortune Thief (2018-03-16): "Fortune Thief doesn't change how much damage is dealt; it just changes how much life that damage makes you lose. Abilities such as lifelink will see the full amount of damage being dealt."
>
> Fortune Thief (2018-03-16): "Fortune Thief's effect applies only if your life total is being reduced by damage. Other effects or costs (such as losing or paying life) can reduce your life total below 1 as normal."
>
> Fortune Thief (2018-03-16): "If your life total is less than 1 but you've somehow avoided losing the game, Fortune Thief's effect won't apply at all if you're dealt damage."
>
> Sustaining Spirit (2004-10-04): "Does not affect damage if you are already at zero or negative life. You still take it all."

The entry also misses rulings on gaining and losing life in the same event:

> Spawn of Mayhem (2019-01-25): "If Spawn of Mayhem gains lifelink, the damage it deals will cause you to simultaneously lose and gain life. If your life total is 1, you won't lose the game."
>
> Firesong and Sunspeaker (2018-04-27): "If a source you control with lifelink deals damage to you, you gain and lose that much life simultaneously. Your life total doesn't change."

Other rulings: the remaining ones of these cards (and of Angel's Grace, Angel of Grace, Ali from Cairo,
Elderscale Wurm and Serra the Benevolent) say that the effect isn't prevention, that the attacker's
controller still gains life from lifelink, and what happens when the source leaves at the same time.

**Recommendation: keep. Confidence: high.** The CR's own example weighs the 5 life gained against the
5 life lost before it asks whether Worship applies. That is the engine's reading. The best argument
against is Fortune Thief's "it just changes how much life that damage makes you lose", which looks at
the loss alone, but it can't outweigh the example. The entry can become "decided", with the example
cited.

The independent reference looks at the loss alone; the CR's example shows that the engine is right and the
reference wrong.

**Cards affected.** Worship, Fortune Thief, Sustaining Spirit, Angel's Grace, Angel of Grace, Ali from
Cairo, Elderscale Wurm and Serra the Benevolent's emblem, when their controller gains life in the
same damage event.

#### 93. `damage-life-loss-per-source`

**Question.** You control Exquisite Blood and Ajani's Pridemate. Two of your creatures hit an opponent
at the same time, for 2 and 3. Does the opponent lose life twice (2, then 3) or once (5)?

> Oracle, Exquisite Blood: "Whenever an opponent loses life, you gain that much life."
>
> Oracle, Ajani's Pridemate: "Whenever you gain life, put a +1/+1 counter on this creature."

**The engine now.** Once for each source. Exquisite Blood triggers twice, for 2 and 3, and the
Pridemate gets two counters.

**The alternative.** Once for each player, for all the damage dealt to them at the same time.
Exquisite Blood triggers once, for 5, and the Pridemate gets one counter. Life totals end the same
either way, and so does Worship's result.

**Rules.** Life gain has special rules that count each source. Life loss has none:

> CR 119.9: "Some triggered abilities are written, “Whenever [a player] gains life, . . . .” Such abilities are treated as though they are written, “Whenever a source causes [a player] to gain life, . . . .”"
>
> CR 702.15e: "If multiple sources with lifelink deal damage at the same time, they cause separate life gain events (see rules 119.9–10)."
>
> CR 120.3a: "Damage dealt to a player by a source without infect causes that player to lose that much life."
>
> CR 120.4c: "Third, damage that’s been dealt is processed into its results, as modified by replacement effects that interact with those results (such as life loss or counters)."
>
> CR 603.2c: "An ability triggers only once each time its trigger event occurs. However, it can trigger repeatedly if one event contains multiple occurrences."

The entry doesn't cite the example under 120.4d (quoted in full in row 92). There, two 5/5 creatures
deal combat damage to one player, and the CR calls it one event with one total:

> CR 120.4d: "That player is at 2 life, and is being attacked by two unblocked 5/5 creatures. ... The damage event starts out as [10 damage is dealt to the defending player]."

**Rulings.** The entry says that no ruling speaks to life lost to several sources at once. It misses
this one:

> Oracle, Ob Nixilis, Captive Kingpin: "Whenever one or more opponents each lose exactly 1 life, put a +1/+1 counter on Ob Nixilis."
>
> Ob Nixilis, Captive Kingpin (2023-05-12): "Ob Nixilis's last ability looks at all combat damage dealt to an opponent in total to determine whether it triggers. For example, if three 1/1 creatures deal combat damage to an opponent, that player loses 3 life. Ob Nixilis's ability won't trigger."

If each source caused its own loss of life, that player would lose exactly 1 life three times, and the
ability would trigger. (The engine already follows this ruling, by adding up the losses for this kind
of trigger only.) The rulings the entry quotes:

> Sanguine Bond (2023-09-01): "Each creature with lifelink dealing combat damage causes a separate life-gaining event. For example, if two creatures you control with lifelink deal combat damage at the same time, Sanguine Bond's ability will trigger twice and you may choose a different opponent for each trigger."
>
> Vizier of Remedies (2017-04-18): "If multiple creatures with wither and/or infect deal damage to a creature at once, Vizier of Remedies causes only one counter fewer to be put on that creature. Its effect doesn’t apply separately for each creature dealing damage."
>
> Exquisite Blood (2012-05-01): "Damage dealt to an opponent usually causes that opponent to lose life. An opponent paying life also causes loss of life."
>
> Exquisite Blood (2012-05-01): "If you and an opponent both lose life simultaneously, and this causes your life total to become 0 or less, you'll lose the game before Exquisite Blood's triggered ability can resolve."
>
> Bloodthirsty Conqueror (2024-11-08): "If you and an opponent both lose life simultaneously, and this causes your life total to become 0 or less, you'll lose the game before Bloodthirsty Conqueror's triggered ability can resolve."
>
> Wax-Wane Witness (2024-07-26): "Wax-Wane Witness’s last ability triggers just once for each life-gaining or life-losing event, no matter how much life was gained or lost."
>
> Vampire Scrivener (2024-11-08): "Each creature with lifelink dealing combat damage causes a separate life-gaining event."

The last two cards trigger on gaining or losing life, yet their rulings give the "each creature is a
separate event" rule only for gaining. Other rulings: Fortune Thief's and Worship's are in row 92;
Requiem Monolith's is about damage dealt to a creature, which triggers once for all the sources.

**Recommendation: switch. Confidence: medium.** Three things point to one event: Ob Nixilis's ruling
says a player hit by three 1/1s "loses 3 life"; the CR's example treats two attackers' damage as one
event; and 119.9 and 702.15e make separate events for life gain only. The engine already combines the
counters that several sources' damage causes (Vizier's ruling). The best argument against: Ob
Nixilis's "one or more opponents each lose" may be a special wording that looks at totals, and 603.2c
allows one event to trigger an ability more than once. If you'd rather keep, the engine is consistent
with Ob Nixilis as it is.

The independent reference already reads it as one loss for each player.

**Cards affected.** Exquisite Blood, Bloodthirsty Conqueror, Mindcrank, Vampire Scrivener, Wax-Wane
Witness and the other "whenever [a player] loses life" cards, when several sources deal damage to one
player at once. Those that say "that much" get the same total; what changes is how often they trigger.

#### 94. `prevented-this-way-once-per-instance`

**Question.** You cast Awe Strike on an attacking 6/6 trampler. It would deal 2 damage to your blocker
and 4 to you at the same time. Awe Strike prevents all 6. Do you gain 6 life once, or 2 and 4 as two
gains?

> Oracle, Awe Strike: "The next time target creature would deal damage this turn, prevent that damage. You gain life equal to the damage prevented this way."
>
> Oracle, Ajani's Pridemate: "Whenever you gain life, put a +1/+1 counter on this creature."

**The engine now.** Once, 6 life. Ajani's Pridemate gets one counter.

**The alternative.** Once for each recipient: 2 life and 4 life. Ajani's Pridemate gets two counters.
The life total is the same.

**Rules.**

> CR 615.5: "Some prevention effects also include an additional effect, which may refer to the amount of damage that was prevented. The prevention takes place at the time the original event would have happened; the rest of the effect takes place immediately afterward."
>
> CR 615.8: "Some prevention effects generated by the resolution of a spell or ability refer to the next time a specific source would deal damage. These effects prevent the next instance of damage from that source, regardless of how much damage that is."
>
> CR 119.9: "Such abilities are treated as though they are written, “Whenever a source causes [a player] to gain life, . . . .”"

The entry doesn't cite 615.13. It is about abilities that trigger on prevention, but it counts the way
the engine does: one application of a prevention effect can cover several damage events at once.

> CR 615.13: "Some triggered abilities trigger when damage that would be dealt is prevented. Such an ability triggers each time a prevention effect is applied to one or more simultaneous damage events and prevents some or all of that damage."

**Rulings.** Awe Strike has none. On what counts as one life gain:

> Ajani's Pridemate (2024-11-08): "However, if a single creature you control with lifelink deals combat damage to multiple creatures, players, planeswalkers, and/or battles at the same time (perhaps because it has trample or was blocked by more than one creature), the ability will trigger only once."
>
> Ajani's Pridemate (2024-11-08): "If you gain an amount of life "for each" of something or "equal to the number" of something, that life is gained as one event and Ajani's Pridemate's ability triggers only once."
>
> Ajani's Pridemate (2024-11-08): "The ability of Ajani's Pridemate triggers just once for each life-gaining event, whether it's 1 life from Dazzling Angel or 4 life from Apothecary Stomper."

On prevention effects and damage dealt at the same time. The last one is missing from the entry; it is
about an effect that lasts all turn:

> Glarecaster (2004-10-04): "If both you and this card would be dealt damage at the same time, or if either you or this card would be dealt damage from multiple sources at the same time, the redirection will apply to both chunks of damage."
>
> Undergrowth Champion (2015-08-25): "If Undergrowth Champion is dealt damage from multiple sources at the same time (for example, if it's blocked by multiple creatures), its prevention effect will apply once to all that damage. You'll remove only one +1/+1 counter."
>
> Oathsworn Knight (2019-10-04): "If multiple sources would deal damage to Oathsworn Knight simultaneously (for example, multiple creatures blocking it), its last ability applies once. All of that damage is prevented, and only one counter is removed."
>
> Phantom Tiger (2022-12-08): "If this creature would be dealt damage from multiple sources at the same time (say, because it's blocked by multiple creatures), all of the damage is prevented and only one +1/+1 counter is removed."
>
> Unstable Footing (2009-10-01): "If they have additional effects that don't depend on the amount of damage prevented, those additional effects will still work. Such effects are applied only once per source of damage."
>
> Leyline of Punishment (2010-08-15): "If they have additional effects that don't depend on the amount of damage prevented, those additional effects will still work. Such effects are applied only once per source of damage."
>
> Chant of Vitu-Ghazi (2005-10-01): "The damage prevention shield lasts for the rest of the turn, and you gain life each time that shield prevents 1 or more damage."

Other rulings: the rest of Ajani's Pridemate's are about lethal damage at the same time, two lifelink
creatures and Two-Headed Giant.

**Recommendation: keep. Confidence: medium.** Awe Strike works once, on one "instance" of damage, and
has one instruction to gain life. 615.13 treats simultaneous damage as one application, and a lifelink
trampler is also one life gain. The best argument against: the rulings that apply an effect "once" are
all about damage to a single recipient, so none decides a trampler's damage to two.

**Cards affected.** Awe Strike is the clearest case. It takes a one-use effect that watches a source
rather than a recipient, damage to several recipients at once, and something that counts life gains.

### Stack, casting and costs (rows 95–98)

#### 95. `together-targets-replaced-by-the-first-group`

**Question.** You activate Deadeye Tracker in a game with two opponents, Ann and Bob. The two cards
must come from one opponent's graveyard, but your answer names one card from Bob's and one from Ann's.
That isn't legal. What should the engine do? (This is about how the engine treats a program or player that answers
wrongly, not about what the card does.)

> Oracle, Deadeye Tracker: "{1}{B}, {T}: Exile two target cards from an opponent's graveyard. This creature explores."

**The engine now.** It picks for you, without asking again: the first legal pair, going through the
players in turn order. If Ann comes first, two of Ann's cards are exiled, even if you named Bob's card
first. If enough of your targets do go together, those are kept.

**The alternatives.** (A) Keep the first card you named and ask you for a second one from the same
graveyard. The engine already does this for choices that aren't targets (row 76,
`together-choice-completed-by-the-player`). (B) Undo the whole activation as an illegal action.

**Rules.** The choice belongs to the player, and an illegal action is undone. No rule lets the game
choose other targets:

> CR 601.2c: "The player announces their choice of an appropriate object or player for each target the spell requires."
>
> CR 115.1: "Some spells and abilities require their controller to choose one or more targets for them."
>
> CR 734.1: "If a player takes an illegal action or starts to take an action but can’t legally complete it, the entire action is reversed and any payments already made are canceled."
>
> CR 101.4: "If multiple players would make choices and/or take actions at the same time, the active player (the player whose turn it is) makes any choices required, then the next player in turn order (usually the player seated to the active player’s left) makes any choices required, followed by the remaining nonactive players in turn order."

**Rulings.** They confirm the restriction, not what to do about a wrong answer:

> Deadeye Tracker (2017-09-29): "You can't activate Deadeye Tracker's ability without targeting two cards in a single opponent's graveyard."

Other rulings: Deadeye Tracker's nine others are about targets that become illegal later and about
exploring.

What the register says about wrong answers elsewhere (the first entry is decided, the second is row 76):

> Register external-agent-invalid-answers, Decision: "`ProtocolAgent` replies to an invalid answer with an error and asks again, up to `max_retries` times (default 3); then the decision gets `Answer::Default`."
>
> Register together-choice-completed-by-the-player, Why: "The choice is the player's, so the result should follow the player's answers rather than the order the engine lists objects in; keeping what can be kept and asking for the rest is the smallest correction of the answer"

**Recommendation: switch, to (A). Confidence: medium.** Targets are the player's most visible choice,
and today the engine can hit an opponent the player didn't want, without saying so. An outside program
isn't told that its answer was wrong either: the list it gets shows every candidate, and the check of
its answer covers only the number of targets and whether each is on the list. (A) keeps the player's
intent and treats targets like other choices. The best argument against: the engine's result is legal,
predictable and only follows a wrong answer, so the change gains nothing for a player who answers
correctly. (B) is closest to the CR, but a program could then repeat the same mistake again and again. If
you reject row 76, keep this one too, so that both kinds of choice stay alike.

**Cards affected.** Cards whose targets must fit together: Deadeye Tracker, "target creatures that
share a creature type", "with different names", "with total mana value N or less". Correct answers
aren't affected.

#### 96. `cost-reductions-in-the-cheapest-order`

**Question.** When several cost reductions apply, the player chooses their order, and sometimes the
order changes the price. May the engine always choose the cheapest order without asking? Example: you
control Morophon (naming Hydra) and Aang, Master of Elements, and cast Hydroid Krasis with X = 6
({6}{G}{U}).

> Oracle, Morophon, the Boundless: "Spells of the chosen type you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only the amount of colored mana you pay."
>
> Oracle, Aang, Master of Elements: "Spells you cast cost {W}{U}{B}{R}{G} less to cast. (This can reduce generic costs.)"

- Morophon first: it takes {G}{U}, then Aang takes five generic mana. You pay {1}.
- Aang first: it takes {G}{U} and three generic mana, and Morophon finds nothing left. You pay {3}.

The same happens with a reduction that stops at one mana. With Heartstone and Sam, Tough Cookie's {2}
ability costs {0} if Heartstone goes first and {1} if Sam does.

> Oracle, Heartstone: "Activated abilities of creatures cost {1} less to activate. This effect can't reduce the mana in that cost to less than one mana."
>
> Oracle, Sam, Loyal Attendant: "Activated abilities of Foods you control cost {1} less to activate."

**The engine now.** The cheapest order, without asking: {1} and {0} in the examples.

**The alternatives.** (A) Ask the player whenever the order can matter. (B) Use the order in which the
effects arrived (the engine before), which could make a player pay more than necessary.

**Rules.**

> CR 601.2f: "The total cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and cost increases, and minus all cost reductions. If multiple cost reductions apply, the player may apply them in any order."
>
> CR 602.2b: "The remainder of the process for activating an ability is identical to the process for casting a spell listed in rules 601.2b–i."
>
> CR 118.7b: "If a cost is reduced by an amount of colored or colorless mana, but the cost doesn’t require mana of that type, the cost is reduced by that amount of generic mana."
>
> CR 118.7c: "If a cost is reduced by an amount of colored mana that exceeds its mana component of that color, the cost’s mana component of that color is reduced to nothing and the cost’s generic mana component is reduced by the difference."

**Rulings.** Rulings on how these reductions count:

> Morophon, the Boundless (2019-06-14): "Morophon's effect reduces the total cost by up to one mana of each color. For example, if a spell of the chosen type costs {4}{R}{W}{W}, it will cost {4}{W} after applying Morophon's effect."
>
> Morophon, the Boundless (2019-06-14): "Cost reduction effects are applied after other cost modifiers, so Morophon can reduce additional costs or alternative costs of spells of the chosen type."
>
> Morophon, the Boundless (2019-06-14): "If a spell has hybrid mana symbols in its mana cost, you choose which half you will be paying before determining the total cost. For example, if a spell of the chosen type costs {2}{W/U}{W/U}, you may choose for the cost to be {2}{W}{U} and then reduce it to {2}."
>
> Aang, Master of Elements (2025-10-02): "To determine the total cost of a spell, start with the mana cost or alternative cost you're paying, add any cost increases, then apply any cost reductions. The mana value of the spell remains unchanged, no matter what the total cost to cast it was."
>
> Khalni Hydra (2010-06-15): "If an effect (such as the one from Lodestone Golem) imposes an additional generic mana cost to casting Khalni Hydra, the Hydra's ability will reduce it too. It'll reduce the amount of green mana you need to spend first, though."
>
> Heartstone (2004-10-04): "It will never reduce any colored mana portion of an activation cost."
>
> Heartstone (2004-10-04): "It will not add a {1} to abilities with no generic mana in their activation cost."
>
> Heartstone (2004-10-04): "The cost reduction can be applied to additional costs."

Two rulings the entry misses. The first confirms how such reductions pass on to generic mana. The
second bears on the only reason to want the dearer order, spending more mana or colors on purpose:

> Eluge, the Shoreless Sea (2024-07-26): "In the case where the first instant or sorcery spell you cast in a turn does cost some {U} but you control more lands with flood counters on them than the number of {U} in that spell’s mana cost, all of the {U} in the cost are reduced first before moving on to the generic mana."
>
> Glinting Creeper (2021-06-18): "Unless a spell or ability allows you to, you can't choose to pay more mana for a spell with a converge ability just to spend more colors of mana. Likewise, if a spell or ability reduces the amount of mana it costs you to cast a spell with converge, you can't ignore that cost reduction in order to spend more colors of mana."

Other rulings: the remaining ones of these cards are about creature types, bending, partners, Food and
when green creatures are counted, not about costs in several orders.

**Recommendation: keep. Confidence: medium.** The CR gives the player the order, so asking would be
the strict reading. But the cheapest order is what a player wants, except to spend extra mana on
purpose. The converge ruling shows that the rules don't favor that: you may not ignore a reduction.
(Choosing a legal but dearer order isn't ignoring one, so a small choice is taken away; that is the
best argument against.) Asking would add a question to every casting with two such effects.

**Cards affected.** Morophon, Edgewalker, Ragemonger, Bard Class and the like together with Aang, Khalni
Hydra or Demilich; Heartstone, Training Grounds, Zirda and other "not less than one mana" effects
together with Sam or an ability's own reduction.

#### 97. `x-of-colors-paid-with-the-first-color-first`

**Question.** Soul Burn's X may be paid with black or red mana, and only the black mana counts for the
life you gain. When the engine pays automatically, which color does it use for X? Example: three
Swamps, three Mountains, X = 2 (total cost {2}{2}{B} with X filled in).

> Oracle, Soul Burn: "Spend only black and/or red mana on X. / Soul Burn deals X damage to any target. You gain life equal to the damage dealt, but not more than the amount of {B} spent on X, the player's life total before the damage was dealt, the planeswalker's loyalty before the damage was dealt, or the creature's toughness."

**The engine now.** Black first, where the rest of the cost can still be paid. Two Swamps pay X, the
third pays {B}, two Mountains pay the {2}, and you gain up to 2 life.

**The alternatives.** Use whatever mana the payment search finds first (a red Mountain could pay X, and
you'd gain less), or ask the player which mana pays X.

**Rules.** The choice of mana is the player's; no rule sets a default:

> CR 107.3a: "If a spell or activated ability has a mana cost, alternative cost, additional cost, and/or activation cost with an {X}, [-X], or X in it, and the value of X isn’t defined by the text of that spell or ability, the controller of that spell or ability chooses and announces the value of X as part of casting the spell or activating the ability."
>
> CR 601.2g: "If the total cost includes a mana payment, the player then has a chance to activate mana abilities (see rule 605, “Mana Abilities”). Mana abilities must be activated before costs are paid."
>
> CR 601.2h: "The player pays the total cost."

A decided entry already has the engine plan payments; a player who wants a particular payment makes
the mana first:

> Register automatic-mana-payment, Why: "The choice rarely matters and the planner keeps the most flexible sources untapped; agents keep full control through priority-time mana abilities."

**Rulings.**

> Soul Burn (2004-10-04): "Will give 1 life for each black mana used, but not more life than the amount of unprevented damage that is dealt."

Other rulings: Emblazoned Golem, the other card with several colors for X, has only kicker rulings.

**Recommendation: keep. Confidence: high.** This is a default, not a rules question, and black is the
color that gives you life. The best argument against: sometimes you'd rather save black mana for
another spell, for example when the target's toughness limits the life gain anyway. You can still do
that by making the mana yourself before you cast.

**Cards affected.** Soul Burn only. The other "Spend only ... mana on X" cards (Crypt Rats, Drain Life,
Consume Spirit, Crimson Hellkite, Atalya) allow one color, and Emblazoned Golem takes one mana of each
color, so the order doesn't matter there.

#### 98. `who-faces-a-dilemma`

**Question.** You "face a dilemma" when you choose modes. Who faces it, if anyone, when a mode is
chosen at random (Umaro), when an opponent chooses it (Library of Lat-Nam), or when a modal spell is
copied? And does it still count if a triggered ability is taken off the stack right after its modes
were chosen, because its targets can't be chosen?

> Oracle, Seven of Nine: "Whenever you face a dilemma, draw a card. (You face a dilemma as you choose one or more modes for a spell or ability.)"
>
> Oracle, Umaro, Raging Yeti: "At the beginning of combat on your turn, choose one at random"
>
> Oracle, Library of Lat-Nam: "An opponent chooses one"

**The engine now.**

1. Random modes: the controller faces the dilemma. You draw for your own Umaro.
2. Modes an opponent chooses: that opponent faces it. If they control Seven of Nine, they draw.
3. Copies: nobody.
4. A triggered ability removed because its targets couldn't be chosen after its modes were: nobody.

**The alternatives.** (A) Nobody faces a dilemma for random modes. (B) The controller always faces it,
even when an opponent chose. For part 4: the player still faced it, because the modes were chosen.

**Rules.**

> CR 700.17: "Some abilities trigger when a player “faces a dilemma.” A player faces a dilemma whenever they choose one or more modes for a spell or ability. Some effects refer to whether a player has “faced a dilemma this turn.” This means that player has chosen one or more modes for a spell or ability this turn."
>
> CR 700.2a: "The controller of a modal spell or activated ability chooses the mode(s) as part of casting that spell or activating that ability."
>
> CR 700.2b: "The controller of a modal triggered ability chooses the mode(s) as part of putting that ability on the stack. If one of the modes would be illegal (due to an inability to choose legal targets, for example), that mode can’t be chosen. If no mode is chosen, the ability is removed from the stack."
>
> CR 700.2e: "Some spells and abilities specify that a player other than their controller chooses a mode for it. In that case, the other player does so when the spell or ability’s controller normally would do so."
>
> CR 700.2g: "A copy of a modal spell or ability copies the mode(s) chosen for it. The controller of the copy can’t choose a different mode."
>
> CR 103.2d: "each player playing with sticker sheets reveals all of their sticker sheets and chooses three of them at random"

(The last one only shows that the CR itself speaks of a player "choosing" at random.)

For part 4, two rules that the entry doesn't quote. A removed triggered ability is "simply removed";
only an illegal action, such as a spell that can't be finished, is undone so that nothing triggers:

> CR 603.3d: "If a choice is required when the triggered ability goes on the stack but no legal choices can be made for it, or if a rule or a continuous effect otherwise makes the ability illegal, the ability is simply removed from the stack."
>
> CR 734.1: "If a player takes an illegal action or starts to take an action but can’t legally complete it, the entire action is reversed and any payments already made are canceled. No abilities trigger and no effects apply as a result of an undone action."

**Rulings.** On random modes:

> Umaro, Raging Yeti (2025-06-06): "As you put Umaro's triggered ability on the stack, you choose a mode at random. Players can respond to the ability knowing which mode was chosen."
>
> Umaro, Raging Yeti (2025-06-06): "In the incredibly rare case where there is no legal target for the last mode, that mode can't be chosen. The first two modes are always eligible to be chosen."
>
> Outlaws' Merriment (2019-10-04): "As you put the triggered ability of Outlaws' Merriment on the stack, you choose a mode at random. Players can respond to the ability knowing which token will be created."
>
> Summon: Magus Sisters (2025-06-06): "As you put one of Summon: Magus Sisters's chapter abilities on the stack, you choose a mode at random. Players can respond to the ability knowing which mode was chosen."
>
> Summon: Magus Sisters (2025-06-06): "The random choice of mode for Summon: Magus Sisters's chapter abilities is made before targets are chosen."
>
> Summon: Magus Sisters (2025-06-06): "In the incredibly rare case where there is no legal target for the first or second mode, those modes can't be chosen at random. Since the third mode doesn't require a target, it is always eligible to be chosen."
>
> Oracle, Chira, All In: "choose one or more modes at random"

**Newer rulings (from the Dec 22 Scryfall data, not in the repository yet).** The entry says that
Seven of Nine has no rulings. It now has six, all dated 2026-10-07. They are the first official word on
dilemmas. The four that bear on this:

- "As long as you choose one or more modes for a spell or ability, you've faced a dilemma. It doesn't
  matter if that spell or ability goes on to resolve or not."
- "If a player chooses no modes for a spell or ability, the player did not face a dilemma. This can
  happen because the instruction to choose modes for the spell or ability is optional ("You may choose
  one," or similar) or because there are no legal modes to choose for a modal triggered ability."
- "An ability that triggers whenever a player faces a dilemma will resolve before the spell or ability
  that caused it to trigger. It resolves even if that spell or ability is countered or otherwise
  leaves the stack without resolving."
- "If a player chooses more than one mode for a spell or ability, that player still faced only one
  dilemma."

The other two define "modal" and explain the errata of older modal cards. One says that a modal spell
or ability has "instructions for a player to choose a number of those options"; it doesn't say that
the player must be the controller.

In the same data, Cmdr. Troi, Outgoing Empath (2026-10-07) settles copies: "Notably, you didn't choose
a mode for the copy and this doesn't count as facing a dilemma."

Checked against these, part by part:

| Part of the engine's reading | What the newer rulings say |
|---|---|
| 1. Random modes: the controller | Nothing directly. The older rulings ("you choose a mode at random") still carry it. |
| 2. An opponent chooses: that opponent | Nothing directly. "If a player chooses ..., that player ... faced" fits. |
| 3. Copies: nobody | Confirmed by Cmdr. Troi's ruling. |
| 4. Ability removed after its modes were chosen: nobody | Contradicted by the plain words of the first ruling. |

**Recommendation: keep parts 1 to 3 (confidence: high) and switch part 4 (confidence: medium).**
The dilemma belongs to whoever chooses, and the random-mode rulings say "you choose". For part 4, the
new ruling asks only whether modes were chosen, not what becomes of the ability. The entry compares it
with undoing an illegal spell, but 603.3d removes the ability; it doesn't undo the choice. The best
argument for keeping part 4: modes without legal targets "can't be chosen" (700.2b), so such an
ability arguably never had a legal choice of modes, and then the second ruling says no dilemma. A spell
or activated ability that is undone should still count for nothing (734.1).

**Cards affected.** Two things in the entry are out of date. The newer data lists Seven of Nine as
legal in Standard, Commander and most other formats (released 2026-11-13), and it has seven more
dilemma cards: Melkotian Adjudicator, Jett Reno, Gabriel Lorca, Obsidian Order Operative, Tell Me What
You See, Elim Garak and The Caretaker. Parts 1 to 3 matter for these with Umaro, Cult of Skaro, Library
of Lat-Nam and copied modal spells. No printed card that reaches part 4 is known: modes without legal
targets are already ruled out before the choice.

### Triggers and durations (rows 99–101)

#### 99. `once-only-delayed-trigger-waits-past-a-false-intervening-if`

**Question.** A spell you cast sets up a delayed ability with no duration, so it can trigger only once:
"When an opponent casts a spell, if you control an artifact, draw a card." (Invented: no printed
card does this.) The opponent casts a spell while you control no artifact, so nothing triggers. You
then get an artifact and the opponent casts another spell. Do you draw?

The closest printed card is Xira. Its event, "that creature dies", can happen only once, so it
can't show the difference:

> Oracle, Xira, the Golden Sting: "Flying, haste / Whenever Xira attacks, put an egg counter on another target creature without an egg counter on it. When that creature dies, if it has an egg counter on it, draw a card and create a 1/1 black Insect creature token with flying."

**The engine now.** Yes, you draw. An occurrence that fails the "if" doesn't use the ability up. It
waits, and triggers once, the first time its event happens with the "if" true. (The exception is
"at the beginning of the next end step, if ...", which can only ever happen once.)

**The alternative.** No. The first spell was "the next time its trigger event occurs". The "if" was
false then, so the ability did nothing, and it's finished.

**Rules.**

> CR 603.7b: "A delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a stated duration, such as “this turn.” If its trigger event occurs more than once simultaneously and the ability doesn’t have a stated duration, the controller of the delayed triggered ability chooses which event causes the ability to trigger."
>
> CR 603.4: "A triggered ability may read “When/Whenever/At [trigger event], if [condition], [effect].” When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is; otherwise it does nothing."

**Rulings.** None settles it. Xira's only ruling is about Xira leaving the battlefield. The nearest
ones found concern a delayed ability that did trigger and was then countered (the entry lacks them;
ten cards have one, the wording varying slightly):

> Voidslime (2024-01-12): "If you counter a delayed triggered ability that triggered at the beginning of the "next" occurrence of a specified step or phase, that ability won't trigger again the following time that phase or step occurs."
>
> Disallow (2017-02-09): "If you counter a delayed triggered ability that triggers at the beginning of the "next" occurrence of a specified step or phase, that ability won't trigger again the following time that phase or step occurs."

Dynaheir shows a different thing: a condition that is part of the event, not an "if". An event that
doesn't match it isn't the ability's event at all, so Dynaheir's ability waits under either reading:

> Oracle, Dynaheir, Invoker Adept: "{T}: When you next activate an ability that isn't a mana ability this turn by spending four or more mana to activate it, copy that ability."
>
> Dynaheir, Invoker Adept (2022-06-10): "Dynaheir has received an update to its Oracle text. Specifically, the delayed triggered ability doesn't trigger if you activate a mana ability that costs four or more mana to activate."

(Other rulings: Dynaheir's second is about haste; the three of Jaya's Phoenix, another card the
entry names, are about copying loyalty abilities.)

**Recommendation: close call, lean switch. Confidence: low.** 603.7b doesn't only say "once"; it says
which time: "the next time its trigger event occurs". 603.4 treats the event and the "if" as two
separate things, so an event with a false "if" is still the event. Switching also matches your own
ruling on "the next time" effects (die rolls), later applied to adapt: the next one uses them up. The
best argument for keeping: 603.7b limits how often the ability triggers, and an ability that did
nothing hasn't triggered yet. Nothing is lost by leaving this until a card needs it.

**Cards affected.** None in the card pool; this is for a future card. Switching would change only
two tests that use invented cards.

#### 100. `lookback-intervening-if-sees-the-board-before`

**Question.** "Dies" and "leaves the battlefield" abilities look back: the game checks them against
the board as it was just before the event. Does that also cover an "if" right after the trigger?
With Lifeline out, Wrath of God destroys every creature at once. Does Lifeline trigger, although no
creature is left afterwards?

> Oracle, Lifeline: "Whenever a creature dies, if another creature is on the battlefield, return the first card to the battlefield under its owner's control at the beginning of the next end step."
>
> Oracle, Attendant of Vraska: "When this creature dies, if you control a Vraska planeswalker, you gain life equal to this creature's power."

**The engine now.** Yes. The "if" is first checked against the board just before the deaths, when
each creature had "another creature" beside it, so Lifeline triggers for each. It's checked again as
the ability resolves, against the board at that time. So normally nothing returns. If someone gets a
creature onto the battlefield in response, the dead creatures do return. The other permanents are
also seen as they looked before the event: if Elesh Norn, Grand Cenobite dies, Drizzt Do'Urden
compares her power with his own while she was still pumping him.

**The alternative.** Check the "if" against the board just after the event. Lifeline wouldn't
trigger at all when everything dies, so a creature arriving in response would bring nothing back.

**Rules.**

> CR 603.10: "Normally, objects that exist immediately after an event are checked to see if the event matched any trigger conditions, and continuous effects that exist at that time are used to determine what the trigger conditions are and what the objects involved in the event look like. However, some triggered abilities are exceptions to this rule; the game “looks back in time” to determine if those abilities trigger, using the existence of those abilities and the appearance of objects immediately prior to the event. The list of exceptions is as follows:"
>
> CR 603.10a: "Some zone-change triggers look back in time. These are leaves-the-battlefield abilities, abilities that trigger when a player sacrifices a permanent, abilities that trigger when a card leaves a graveyard, and abilities that trigger when an object that all players can see is put into a hand or library."
>
> CR 603.4: "When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers, it checks the stated condition again as it resolves."

**Rulings.** Two rulings take for granted that the ability triggered even though the "if" was
already false after the event:

> Lifeline (2010-03-01): "If more than one creature is on the battlefield and all the creatures on the battlefield go to the graveyard at once, then none of them are returned at end of turn. This is because Lifeline’s ability has an intervening-if clause, which means that there must be at least one creature on the battlefield at the time the ability resolves."
>
> Attendant of Vraska (2018-10-05): "If you don’t control a Vraska planeswalker as Attendant of Vraska’s triggered ability resolves, possibly because Vraska left the battlefield at the same time as Attendant of Vraska, you won’t gain life."

Three more check the game just before the event, or at the time of the death:

> Bridge from Below (2018-12-07): "If Bridge from Below isn't in your graveyard immediately before a creature dies, its abilities won't trigger at all. If Bridge from Below isn't still in your graveyard as its first ability resolves, you won't create a token."
>
> Kodama of the Center Tree (2005-02-01): "Soulshift is a leaves the battlefield trigger, so the gamestate is referenced immediately before the Soulshift trigger to determine the value of X. Soulshift X includes Kodama of the Center Tree. So, X is always at least 1."
>
> Drizzt Do'Urden (2021-07-23): "Drizzt's last ability checks his power both at the time the creature dies and at the time the ability resolves. Notably, this means that if several creatures with power greater than Drizzt's die at the same time, Drizzt's ability will trigger that many times, but some of those abilities may not put counters on him as they resolve."

Others that agree, which the entry lacks:

> The Ooze (2026-01-27): "If enough -1/-1 counters are put on a creature you control at the same time to make its toughness 0 or less (or the damage marked on it to be lethal), the number of +1/+1 counters on it before it got any -1/-1 counters will be used to determine how many Mutagen tokens you get. For example, if there are three +1/+1 counters on a creature and it gets four -1/-1 counters, you'll get three Mutagen tokens. That's because The Ooze's triggered ability checks the creature's existence just before it leaves the battlefield, and it still has all those counters on it at that point."
>
> Rhys, the Evermore (2025-11-17): "If a creature with persist that has +1/+1 counters on it receives enough -1/-1 counters to cause it to be destroyed by lethal damage or put into its owner's graveyard for having 0 or less toughness, persist won't trigger and the card won't return to the battlefield. That's because persist checks the creature as it last existed on the battlefield, and it still had -1/-1 counters on it at that point."
>
> Oculus Whelp (2023-04-14): "If Oculus Whelp dies at the same time as your transformed permanents, its ability will trigger, and you’ll draw a card. (This wouldn’t be true if the ability were worded differently, in case you were wondering.)"

(Oculus Whelp has "When this creature dies, draw a card" only as long as you control a transformed
permanent. That is about the ability existing, not about an "if", but it's the same look back.)

On cards with an "if" about more than one place, and on destruction in several steps:

> Wretched Camel (2017-07-14): "For abilities that trigger only if you control a Desert or there is a Desert card in your graveyard, one condition must be true as the ability triggers and one must be true as the ability resolves. They don’t have to be the same condition, though. For example, you could sacrifice your only Desert after the ability triggers but before it has resolved."
>
> Austere Command (2020-11-10): "Each of the chosen modes happens sequentially. If a permanent has an ability that triggers whenever it or another permanent is destroyed, it will see permanents destroyed at the same time as it or before it, but not permanents destroyed by later modes."

Oubliette, for the case where it dies together with Lifeline and the only creature. The creature
phasing in wasn't there before the event:

> Oubliette (2020-08-07): "A creature phased out by Oubliette doesn't phase in during its controller's untap step as normal. Rather, it phases in immediately after Oubliette leaves the battlefield."
>
> Oubliette (2020-08-07): "While a permanent is phased out, it's treated as though it doesn't exist. It can't be the target of spells or abilities, its static abilities have no effect on the game, its triggered abilities can't trigger, it can't attack or block, and so on."

(Other rulings: the rest in the entry's Rules field are about other parts of those cards, or about
Twincast, Vigorous Charge, Syr Vondam, Vraska, Xira and Elesh Norn, and don't bear on this.)

**Recommendation: keep. Confidence: high.** 603.10 says the game looks back "to determine if those
abilities trigger", and 603.4 makes the "if" part of whether an ability triggers. Attendant of
Vraska's ruling only makes sense this way: it has the ability resolving after Vraska left at the same
moment. Lifeline's ruling likewise explains the empty result by the check on resolution, not by a
failure to trigger. The best argument against is that no rule says in so many words which moment the
first check of the "if" uses.

**Cards affected.** Lifeline, Attendant of Vraska, Drizzt Do'Urden, Fight for the Throne, Wretched
Camel, Kraven the Hunter and Vigorous Charge. Pelt Collector ("if that creature's power is greater
than this creature's") is in the same position as Drizzt, though the entry doesn't name it.

#### 101. `once-each-turn-caps-additional-triggers`

**Question.** You control Teysa Karlov and Vraan, Executioner Thane, and another creature you control
dies. Teysa says the ability "triggers an additional time". Vraan says it "triggers only once each
turn". Does each opponent lose 2 life or 4?

> Oracle, Vraan, Executioner Thane: "Whenever one or more other creatures you control die, each opponent loses 2 life and you gain 2 life. This ability triggers only once each turn."
>
> Oracle, Teysa Karlov: "If a creature dying causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time."

**The engine now.** 2 life. The additional time does nothing, because it would be a second
triggering that turn.

**The alternatives.** (a) 4 life: count how many times the ability triggers for this one death, and
let "only once each turn" stop only a later death that turn. (b) Once, but not counted as used if
the ability is countered. Elvish Warmaster's ruling below rules (b) out.

**Rules.**

> CR 603.2d: "An ability may state that a triggered ability triggers additional times. In this case, rather than simply determining that such an ability has triggered, determine how many times it should trigger, then that ability triggers that many times. An effect that states that an ability triggers additional times doesn’t invoke itself repeatedly and doesn’t apply to other effects that affect how many times an ability triggers."
>
> CR 603.2c: "An ability triggers only once each time its trigger event occurs. However, it can trigger repeatedly if one event contains multiple occurrences."
>
> CR 603.2h: "A triggered ability may have an instruction followed by “Do this only once each turn.” This ability triggers only if its source’s controller has not yet taken the indicated action that turn."

**Rulings.** The first is about the same sentence without "each turn":

> Oracle, Acrobatic Cheerleader: "Survival — At the beginning of your second main phase, if this creature is tapped, put a flying counter on it. This ability triggers only once."
>
> Acrobatic Cheerleader (2024-09-20): "Once Acrobatic Cheerleader's ability triggers, it won't trigger again as long as it remains on the battlefield, even if the triggered ability is countered or the flying counter is somehow removed. If an effect would cause Acrobatic Cheerleader's ability to trigger again, that part of the effect won't do anything."
>
> Elvish Warmaster (2021-02-05): "Once the triggered ability has triggered once during a turn, it can't trigger again, even if the triggered ability is still on the stack, has been countered, or has otherwise left the stack."
>
> G'raha Tia (2025-06-06): "If G'raha Tia and one or more other creatures and/or artifacts you control die at the same time, its last ability will trigger once (as long as it hasn't already triggered this turn)."
>
> Teysa Karlov (2019-01-25): "Teysa's effect doesn't copy the triggered ability; it just causes the ability to trigger twice. Any choices made as you put the ability onto the stack, such as modes and targets, are made separately for each instance of the ability. Any choices made on resolution, such as whether to pay a cost for that triggered ability, are also made separately."

A search of the rulings of the cards with this limit, and of those that make abilities trigger an
additional time, found none about the two together. Vraan has no rulings. The other rulings of
Teysa, Panharmonicon and similar cards are about which events count, about two copies of the card,
and about choices made for each instance.

**Recommendation: keep. Confidence: high.** The card says the ability triggers only once each turn,
and Teysa's ruling says her effect makes the ability "trigger twice". Those can't both happen, and
Acrobatic Cheerleader's ruling says which gives way: the part of an effect that would cause it to
trigger again "won't do anything". The rules also have a looser limit, "Do this only once each turn"
(603.2h), for abilities that may trigger more often. The best argument against is 603.2d's method:
work out the number of triggers for the event first, then trigger that many times.

**Cards affected.** The 145 cards with "This ability triggers only once each turn" (Vraan, Welcoming
Vampire, Elvish Warmaster, G'raha Tia, Homicide Investigator, ...) together with Teysa Karlov,
Panharmonicon, Roaming Throne, Delney, Annie Joins Up and the like.

### Zones and objects (rows 102–107)

#### 102. `cost-exiled-cards-include-the-source`

**Question.** The Book's cost exiles the Book itself together with Eye of Vecna and Hand of Vecna.
Vecna gets "all triggered abilities of the exiled cards". Does that include the Book's own end-step
ability?

> Oracle, The Book of Vile Darkness: "At the beginning of your end step, if you lost 2 or more life this turn, create a 2/2 black Zombie creature token. / {T}, Exile The Book of Vile Darkness and artifacts you control named Eye of Vecna and Hand of Vecna: Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all triggered abilities of the exiled cards."

**The engine now.** Yes. Vecna has four triggered abilities: the Book's, the Hand's and the Eye's
two. The cost exiles one Eye and one Hand.

**The alternatives.** (a) Vecna has three, without the Book's, so it makes no Zombies. (b) For the
second question in the entry, if you somehow controlled two Eyes: the cost exiles every artifact with
either name, and Vecna gets the abilities of each.

**Rules.**

> CR 400.7j: "If an effect causes an object to move to a public zone, other parts of that effect can find that object. If the cost of a spell or ability causes an object to move to a public zone, that spell or ability’s effects can find that object."
>
> CR 111.3: "The spell or ability that creates a token may define the values of any number of characteristics for the token. This becomes the token’s “text.”"

**Rulings.** All three of the Book's rulings:

> The Book of Vile Darkness (2021-07-23): "In the vast majority of cases, Vecna will gain the triggered ability printed on Hand of Vecna and the two triggered abilities printed on Eye of Vecna."
>
> The Book of Vile Darkness (2021-07-23): "In some strange cases, you might make something into a copy of the Eye and/or Hand of Vecna and then exile that copy to activate The Book of Vile Darkness's ability. The ability that creates Vecna will look at the cards in exile, not the permanents on the battlefield, so it's possible to have Vecna gain different triggered abilities."
>
> The Book of Vile Darkness (2021-07-23): "The Book of Vile Darkness has received an update to its Oracle text. Specifically, the triggered abilities that Vecna gains are part of its copiable values. This means any enters-the-battlefield triggered abilities it gains (such as the one from Eye of Vecna) will trigger."

(Eye of Vecna has none. Hand of Vecna's two are about the size of its bonus and which creature gets
it.)

**Recommendation: keep. Confidence: high.** The Oracle text decides it. The Book is one of the cards
the cost exiles, and "the exiled cards" has no exception. The first ruling above is the best argument
against, because it lists three abilities and leaves out the Book's. It doesn't say Vecna gets only
those, though, and if it did, your standing policy is that the Oracle text wins. The second judge
audit reached the same result:

> docs/agents/reports/judge-audit-2.md: "The adjudicator found it settled by the Oracle text: the Book exiles itself and Vecna gets "all triggered abilities of the exiled cards". The ruling is about the usual case, not an exhaustive list."

One Eye and one Hand is the less certain half (medium). The plural "artifacts" fits two names, one
artifact each, and both cards are legendary, so it rarely matters.

**Cards affected.** The Book of Vile Darkness only.

#### 103. `land-play-replaced-by-its-own-instead-is-played`

**Question.** You play Lotus Vale as your land for the turn and sacrifice two untapped lands. Its own
text then puts it onto the battlefield. Did you play a land? City of Traitors, Horn of Greed and
Fastbond trigger if you did; Deep Gnome Terramancer triggers if you didn't.

> Oracle, Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard."
>
> Oracle, Horn of Greed: "Whenever a player plays a land, that player draws a card."
>
> Oracle, City of Traitors: "When you play another land, sacrifice this land."
>
> Oracle, Deep Gnome Terramancer: "Mold Earth — Whenever one or more lands enter under an opponent's control without being played, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."

**The engine now.** You played it. Horn of Greed draws a card and City of Traitors is sacrificed.
Deep Gnome Terramancer doesn't trigger.

**The alternative.** Lotus Vale's effect put it there, so it wasn't played. Horn of Greed draws
nothing, City of Traitors stays, and Deep Gnome Terramancer triggers. It would still use up your land
play for the turn.

**Rules.**

> CR 116.2a: "Playing a land is a special action. To play a land, a player puts that land onto the battlefield from the zone it was in (usually that player’s hand)."
>
> CR 305.1: "Playing a land is a special action; it doesn’t use the stack (see rule 116). Rather, the player simply puts the land onto the battlefield."
>
> CR 614.6: "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities."
>
> CR 603.2g: "An ability triggers only if its trigger event actually occurs. An event that’s prevented or replaced won’t trigger anything."
>
> CR 305.4: "Effects may also allow players to “put” lands onto the battlefield. This isn’t the same as “playing a land” and doesn’t count as a land played during the current turn."
>
> CR 701.18a: "Putting a land onto the battlefield as the result of a spell or ability isn’t the same as playing a land."

**Rulings.** Those that deny a land was played are all about a spell or ability putting it onto the
battlefield, without the special action:

> Horn of Greed (2004-10-04): "Playing a land will trigger it, but putting a land onto the battlefield as part of an effect will not."
>
> City of Traitors (2004-10-04): "City of Traitors does not trigger on lands that are put onto the battlefield without playing them."
>
> Fastbond (2004-10-04): "You take damage when you play a land using the "play a land" action. Such an action can be your regular "play a land", one enabled by Fastbond, or ones enabled through other effects."
>
> Fastbond (2004-10-04): "You do not take damage when you "put a land onto the battlefield" through the effect of a spell or ability."
>
> Gaea's Touch (2014-02-01): "The land enters the battlefield directly from your hand, but it is not “played”. This means it does not count towards the number of lands played this turn and doesn’t trigger abilities that would trigger if the Forest had been played."

On the lands' own replacement effects, and on Land Equilibrium applying after one:

> Lotus Vale (2008-04-01): "If you don't sacrifice the lands, Lotus Vale never enters — it goes directly to your graveyard."
>
> Heart of Yavimaya (2004-10-04): "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
>
> Land Equilibrium (2009-10-01): "If a land that would enter has its own "If [this land] would enter" replacement effect, the player who will control that land chooses which replacement effect to apply. After applying one, if the other one would still be applicable, it's then applied."
>
> Land Equilibrium (2009-10-01): "This effect applies no matter how the land would enter: because an opponent plays it, or because a spell or ability allows that opponent to put it onto the battlefield. Note that it doesn't matter under whose control the land enters. If the opponent would put the land onto the battlefield under someone else's control (as a result of Yavimaya Dryad's ability, for example), that opponent will still have to sacrifice a land."

Two rulings the entry lacks. The first treats playing a land and a land entering as separate events
(Ancient Greenwarden doubles abilities triggered by "a land entering"). The second is the same
situation for discarding: the card's own "instead" puts it onto the battlefield, and it was still
discarded.

> Ancient Greenwarden (2020-09-25): "An ability that triggers whenever you play a land won't trigger an additional time."
>
> Obstinate Baloth (2022-10-14): "If you discard Obstinate Baloth and put it onto the battlefield, you've still discarded it. Abilities that trigger when you discard a card will still trigger."

(Other rulings: Scorched Ruins, Balduvian Trading Post, Kjeldoran Outpost and Lake of the Dead repeat
the sacrifice rulings above; the rest are about mana, Containment Priest or Mox Diamond.)

**Recommendation: keep. Confidence: medium.** You took the special action of playing that land, and
it ended up on the battlefield. What Lotus Vale replaces is its entering, not your playing it, so
603.2g doesn't stop a "plays a land" ability. Obstinate Baloth's ruling handles the same structure
the same way. The best argument against is the wording: the land arrives through an effect that says
"put this land onto the battlefield", and 305.4 says that isn't playing it.

**Cards affected.** Lotus Vale, Scorched Ruins, Heart of Yavimaya, Balduvian Trading Post, Kjeldoran
Outpost, Lake of the Dead, Soldevi Excavations and Sheltered Valley, with any "plays a land" ability.

#### 104. `land-play-replaced-into-another-zone`

**Question.** You play a land and it never reaches the battlefield. Case 1: Dryad Arbor, a land that
is also a creature, while Containment Priest is out, so it's exiled. Case 2: Lotus Vale with nothing
to sacrifice, so it goes to your graveyard. Either way your land play is used up. Do "plays a land"
abilities trigger?

> Oracle, Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile it instead."
>
> Oracle, Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard."
>
> Oracle, Horn of Greed: "Whenever a player plays a land, that player draws a card."

**The engine now.** The two cases differ. Case 1: yes, Horn of Greed draws and City of Traitors is
sacrificed. Case 2: no, neither triggers.

**The alternatives.** (a) Yes in both: you played a land, wherever it went. Case 2 changes, and Horn
of Greed draws for the lost Lotus Vale. (b) No in both: a land that never entered wasn't played. Case
1 changes, and Horn of Greed draws nothing for the exiled Dryad Arbor.

**Rules.**

> CR 116.2a: "Playing a land is a special action. To play a land, a player puts that land onto the battlefield from the zone it was in (usually that player’s hand)."
>
> CR 701.18a: "To play a land means to put it onto the battlefield from the zone it’s in (usually the hand)."
>
> CR 305.2a: "To determine whether a player can play a land, compare the number of lands the player can play this turn with the number of lands they have already played this turn (including lands played as special actions and lands played during the resolution of spells and abilities). If the number of lands the player can play is greater, the play is legal."
>
> CR 614.6: "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities."
>
> CR 603.2g: "An ability triggers only if its trigger event actually occurs. An event that’s prevented or replaced won’t trigger anything."

**Rulings.** On the lands and the two replacement effects:

> Lotus Vale (2008-04-01): "If you don't sacrifice the lands, Lotus Vale never enters — it goes directly to your graveyard."
>
> Scorched Ruins (2008-04-01): "If you don't sacrifice the lands, Scorched Ruins never enters — it goes directly to your graveyard."
>
> Mox Diamond (2008-05-01): "If you don't discard a land card, Mox Diamond never enters. It won't trigger abilities that look for something entering, and you won't get the opportunity to tap it for mana."
>
> Dryad Arbor (2021-03-19): "Dryad Arbor is played as a land. It doesn't use the stack, it's not a spell, it can't be responded to, it has no mana cost, and it counts as your land play for the turn."
>
> Containment Priest (2021-03-19): "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled. Conversely, if a creature card wasn't cast and is entering the battlefield as a noncreature permanent (for example, Heliod, Sun-Crowned with insufficient devotion), it won't be exiled."
>
> Horn of Greed (2004-10-04): "Playing a land will trigger it, but putting a land onto the battlefield as part of an effect will not."
>
> Fastbond (2004-10-04): "You take damage when you play a land using the "play a land" action. Such an action can be your regular "play a land", one enabled by Fastbond, or ones enabled through other effects."

None of these says whether a land that ended up elsewhere was played. The entry lacks these rulings,
which answer the matching question for discarding. A discard is defined the same way, as a move from
one zone to another:

> CR 701.9a: "To discard a card, move it from its owner’s hand to that player’s graveyard."
>
> Obstinate Baloth (2022-10-14): "If you discard Obstinate Baloth and put it onto the battlefield, you've still discarded it. Abilities that trigger when you discard a card will still trigger."
>
> Nephalia Academy (2016-07-13): "When you apply Nephalia Academy’s effect, the card was still discarded. Abilities that trigger when a card is discarded will still trigger."
>
> Rest in Peace (2018-03-16): "If a card is discarded while Rest in Peace is on the battlefield, abilities that function when a card is discarded (such as madness) still work, even though that card never reaches a graveyard. In addition, spells or abilities that check the characteristics of a discarded card (such as Chandra Ablaze's first ability) can find that card in exile."

And these two, one on each side. Ancient Greenwarden doubles abilities triggered by a land
entering, so its ruling makes playing a separate event. Rocco's simply assumes a played land is on
the battlefield:

> Ancient Greenwarden (2020-09-25): "An ability that triggers whenever you play a land won't trigger an additional time."
>
> Rocco, Street Chef (2023-05-12): "If Rocco's last ability triggers because a spell was cast, that ability will resolve before that spell does. If the ability triggers because a land was played, the land will be on the battlefield by the time you put the ability on the stack. If the land entering the battlefield causes any triggered abilities to trigger, those abilities and Rocco's ability will be put on the stack at the same time, with the abilities controlled by the player whose turn it is going on the stack first (and thus resolving last)."

(Other rulings: the rest in the entry's Rules field are about mana, summoning sickness, Dryad Arbor's
color and types, or lands put onto the battlefield without being played.)

**Recommendation: switch, to (a): yes in both cases. Confidence: medium.** Both cases should get the
same answer; no rule separates them, and the engine treats them differently only because of how the
two replacements are worded. Between (a) and (b), the discard rulings point to (a): the action still
happened even though its usual destination was replaced, including by the card's own "instead". It
also fits the land count: 305.2a counts the lands you "have already played", and the engine counts this one in
both cases. (Its memory of whether you played a land this turn, which River of Tears asks for, follows the
trigger instead, so it differs between the cases today; the switch would fix that too.) The best argument for (b) is that 701.18a defines playing a land as putting it onto the
battlefield, and Lotus Vale "never enters". Row 103 goes with this one: both rest on your having
taken the special action.

**Cards affected.** Case 2 (the one that would change): Lotus Vale, Scorched Ruins, Heart of
Yavimaya, Balduvian Trading Post, Kjeldoran Outpost, Lake of the Dead and Soldevi Excavations played
with nothing to sacrifice. Case 1: Dryad Arbor, or lands made creatures (Life and Limb), with
Containment Priest. Both matter only with a "plays a land" ability around.

#### 105. `library-reorder-which-cards`

**Question.** When a library is "reordered", revealed cards in it become new objects, so effects
that were following them lose them. The rules don't say when a card counts as reordered. Temporal
Aperture has revealed your top card and lets you play it for free. You scry 1 and leave it on top.
Can you still play it? What if you scry 2 and put both cards back in the same order?

> Oracle, Temporal Aperture: "{5}, {T}: Shuffle your library, then reveal the top card. Until end of turn, for as long as that card remains on top of your library, play with the top card of your library revealed and you may play that card without paying its mana cost. (If it has X in its mana cost, X is 0.)"

**The engine now.** An instruction that places two or more cards reorders all of them, even in their
old order. A single card is reordered only if it moved. A card that merely shifts because others
moved isn't reordered. So after the scry 1 you can still play the card; after the scry 2 you can't.
A shuffle reorders everything.

**The alternatives.** (a) Every card an instruction places is reordered, even one put back where it
was: you lose the card after the scry 1 too. (b) Only cards whose position really changed: you keep
it after the scry 2 as well, if you put both back as they were.

**Rules.**

> CR 701.20d: "If cards in a player’s library are shuffled or otherwise reordered, any revealed cards that are reordered stop being revealed and become new objects."
>
> CR 401.4: "If an effect puts two or more cards in a specific position in a library at the same time, the owner of those cards may arrange them in any order. That library’s owner doesn’t reveal the order in which the cards go into the library."
>
> CR 701.22a: "To “scry N” means to look at the top N cards of your library, then put any number of them on the bottom of your library in any order and the rest on top of your library in any order."
>
> CR 701.20a: "If an effect causes a card to be revealed, it remains revealed for as long as necessary to complete the parts of the effect that card is relevant to."
>
> CR 401.6: "If an effect causes a player to play with the top card of their library revealed, and that particular card stops being revealed for any length of time before being revealed again, it becomes a new object."

**Rulings.** On a card left in place:

> Lurking Predators (2009-10-01): "You must put the revealed card onto the battlefield if it's a creature card. If it's not a creature card and you don't put it on the bottom of your library, it stops being revealed and simply remains on top of your library."
>
> Temporal Aperture (2004-10-04): "If your library is shuffled or that card otherwise leaves the top of your library, the effect ends."

On who knows the order, and on what is called reordering:

> Temple of Mystery (2013-09-15): "You choose how to order cards returned to your library after scrying no matter where you put them."
>
> Temple of Mystery (2013-09-15): "When you scry, you may put all the cards you look at back on top of your library, you may put all of those cards on the bottom of your library, or you may put some of those cards on top and the rest of them on the bottom."
>
> Animist's Awakening (2015-06-22): "No player will know the order of the cards put on the bottom of your library. Practically speaking, the cards should be shuffled (although this is not the game action of "shuffling")."
>
> Animist's Awakening (2015-06-22): "If you have X or less cards in your library, you'll reveal all the cards from your library, put all land cards from among them onto the battlefield tapped, and then put the rest of the cards back in your library in a random order. (This is effectively the same as shuffling your library, although it's still not technically a shuffle.)"
>
> Recross the Paths (2008-04-01): "If you have only nonland cards in your library, you reveal your entire library (one card at a time), rearrange it however you like, and then clash."
>
> Recross the Paths (2008-04-01): "You put the revealed nonland cards on the bottom of your library before you clash."
>
> Courser of Kruphix (2021-03-19): "While playing with the top card of your library revealed, if you draw multiple cards, reveal each one before you draw it. If you put multiple cards on top of your library at once, reveal only the one new top card."
>
> Wan Shi Tong, All-Knowing (2025-10-02): "Wan Shi Tong, All-Knowing's last ability triggers only when cards are put into a library from somewhere other than the library. It won't trigger when you scry, surveil, or otherwise reorder cards in your library."

Two the entry lacks. Bombardment is a playtest card, but its ruling covers a group put back in a
random order, whether or not a card happens to land in its old place. Topography Tracker's speaks of
the same card after it's left on top:

> Bombardment (2019-11-12): "If any portion of your library is randomized, those cards become new objects that aren’t Missiles."
>
> Topography Tracker (2023-11-10): "Some spells or abilities might cause a creature to explore multiple times in a row. If you reveal a nonland card when a creature explores and leave it on top of your library, then the creature explores again immediately afterwards, you'll reveal the same card again."

(Other rulings: those of Telling Time, Munda, Spin into Myth and the remaining ones of the cards above
are about small libraries, targets, timing and playing the card.)

**Recommendation: keep. Confidence: medium.** A card left alone in its place hasn't been reordered in
any ordinary sense, and Lurking Predators' ruling says it "simply remains". With several cards the
order is chosen in secret (401.4), so the other players can't tell which card went where, and
treating them all as reordered gives nothing away. Bombardment's ruling does the same for a random
order. The best argument against is for (b): with Temporal Aperture the new top card is revealed
again at once, so everyone can see what looks like the same card still on top.

**Cards affected.** Temporal Aperture is the main card where a player would notice. In principle it
covers scry, surveil, fateseal, clash and every "put the rest back" effect on revealed cards.

#### 106. `looked-at-library-cards-stay-the-same-objects`

**Question.** Row 105 is about revealed cards. The rules say looking at a card follows the same rules
as revealing it. So when you scry, or put back the four cards you looked at with Sage Owl, do those
cards become new objects too?

> Oracle, Sage Owl: "Flying / When this creature enters, look at the top four cards of your library, then put them back in any order."

**The engine now.** No. Cards you only looked at stay the same objects when you put them back or
shuffle. This is recorded as a deviation: the engine knowingly doesn't follow the rule's letter.

**The alternative.** Follow the letter: the engine remembers which library cards each player has
looked at, and makes them new objects when they're reordered. In the example you would see no
difference. Only an effect that still referred to one of those cards afterwards would lose it.

**Rules.**

> CR 701.20e: "Some effects instruct a player to look at one or more cards. Looking at a card follows the same rules as revealing a card, except that the card is shown only to the specified player."
>
> CR 701.20d: "If cards in a player’s library are shuffled or otherwise reordered, any revealed cards that are reordered stop being revealed and become new objects."
>
> CR 401.5: "Some effects tell a player to play with the top card of their library revealed, or say that a player may look at the top card of their library."
>
> CR 401.6: "If an effect causes a player to play with the top card of their library revealed, and that particular card stops being revealed for any length of time before being revealed again, it becomes a new object."

**Rulings.** None says what becomes of a card that was looked at and put back. Sage Owl has no
rulings, and Telling Time's one is about small libraries. Two that come near, both missing from the
entry:

> Bombardment (2019-11-12): "If any portion of your library is randomized, those cards become new objects that aren’t Missiles."
>
> Pyroclast Consul (2008-04-01): "If you have multiple creatures with kinship abilities, each triggers and resolves separately. You’ll look at the same card for each one, unless you have some method of shuffling your library or moving that card to a different zone."

The first (a playtest card's) makes even unrevealed cards new objects when they're put in a random
order, which points toward the letter of the rule. The second calls a looked-at card left in place
"the same card", which fits both readings, since nothing was reordered.

**Recommendation: keep. Confidence: medium.** The letter of 701.20e with 701.20d favors the
alternative, and that is the best argument for switching. But a text search of the Oracle texts found
no card, outside playtest and digital-only ones, that follows a looked-at card after it goes back
into the library, so no game should play differently. Following the letter would mean tracking who has
looked at what, for no visible gain. Keep it as a listed deviation, and revisit it if a card ever
cares.

**Cards affected.** None visibly. In principle: scry, surveil and fateseal, Sage Owl, Telling Time
and similar effects, and cards that let you look at your top card any time (Experimental Frenzy,
Vizier of the Menagerie).

#### 107. `meld-component-of-a-merged-permanent-is-on-the-battlefield`

**Question.** Your Gemrazer mutates over your Graf Rats, a meld card. An opponent's Ixidron enters and
turns all other nontoken creatures face down. Does your pile turn face down? A pile with a
double-faced card in it can't be, but the newest rules no longer count meld cards as double-faced.

> Oracle, Ixidron: "As this creature enters, turn all other nontoken creatures face down. (They're 2/2 creatures.)"
>
> Oracle, Gemrazer: "Mutate {1}{G}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)"

**The engine now.** No. The pile stays a face-up Gemrazer with all its abilities, whether the meld
card is on top or underneath.

**The alternative.** Only the top card counts. With Gemrazer on top, the whole pile, Graf Rats
included, becomes a face-down 2/2. With Graf Rats on top, nothing would happen.

**Rules.**

> CR 713.7: "Meld cards on the battlefield can’t be turned face down. If a spell or ability tries to turn a meld card on the battlefield face down, nothing happens and the resulting effect doesn’t change any of that permanent’s characteristics or copiable values."
>
> CR 713.1: "Meld cards each have a Magic card face on one side and half of an oversized card face on the other. They are not considered double-faced cards (although they were under previous rules)."
>
> CR 731.2f: "If a merged permanent is turned face down, each face-up component that represents it is turned face down."
>
> CR 731.2j: "A face-up merged permanent that contains a double-faced component can’t be turned face down. If a spell or ability tries to turn a face-up merged permanent that contains a double-faced component face down, nothing happens and that effect doesn’t change any of its characteristics or their copiable values."
>
> CR 731.2: "That permanent becomes a merged permanent represented by the card or copy that represented that object in addition to any other components that were representing it."
>
> CR 712.13: "Double-faced permanents can’t be turned face down. If a spell or ability tries to turn a double-faced permanent face down, nothing happens and the resulting effect doesn’t change any of its characteristics or copiable values."

**Rulings.** No ruling covers a merged permanent being turned face down: a search for mutate, merged,
meld and double-faced together with "face down" found none. These two, which the entry lacks, are the
nearest. They date from when meld cards still counted as double-faced:

> Illithid Harvester (2022-06-10): "Illithid Harvester's triggered ability can't turn double-faced cards face down."
>
> Cyber Conversion (2023-10-13): "Double-faced permanents that are already on the battlefield can't be turned face down this way. However, a double-faced card can be put onto the battlefield face down from another zone this way."

(Other rulings: Graf Rats' and Midnight Scavengers' are about Chittering Host's bonus, a link to an
article, and {X} in mana costs; Gemrazer has none; Ixidron's are about which creatures it affects and
what a face-down creature looks like.)

**Recommendation: keep. Confidence: medium.** Turning the pile face down would turn each card in it
face down (731.2f). One of those is a meld card on the battlefield, and 713.7 says that can't happen.
731.2j already keeps a pile face up for a double-faced card anywhere in it. Meld cards were covered
by that rule until they were split off, and nothing suggests the result was meant to change. The best
argument against is that 731.2j names only double-faced components, and 713.7 speaks of "that
permanent", as if the meld card were the whole permanent.

**Cards affected.** Non-Human meld creatures with a mutate creature merged onto them (Graf Rats, Bruna,
the Fading Light, Gisela, the Broken Blade, Phyrexian Dragon Engine, Titania, Voice of Gaea, and
melded creatures such as Chittering Host), and only when something turns them face down (Ixidron,
Cyber Conversion, Illithid Harvester).

## Part 5: readings a worker or a review decided, for you to confirm (rows 108–114)

Seven register entries are marked "decided" because the rules or close rulings settle them, or because
no real game reaches them, but you haven't confirmed them. (An eighth, one "create" naming several
kinds of tokens, is row 47; five older ones are row 52.)

#### 108. `replacing-instructions-run-as-the-effect-applies`

**Question.** Day of Judgment destroys Kalitas, Soul Warden and an opponent's creature together.
Kalitas replaces that creature's death with "exile that card and create a 2/2 black Zombie creature
token". When, compared with the other deaths, does that happen?

> Oracle, Kalitas, Traitor of Ghet: "If a nontoken creature an opponent controls would die, instead exile that card and create a 2/2 black Zombie creature token."

**The engine now.** All one event. Soul Warden, dying at the same time, doesn't see the Zombie enter.
Effects that existed when the event began apply to all of it, even if their source dies in it.

**The alternative.** Do the other deaths first, then Kalitas's instructions. Soul Warden still doesn't
trigger, but a dying creature's "enters with a counter" effect would no longer reach the Zombie.

> CR 614.6: "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities."
>
> Rhythm of the Wild (2019-05-03): "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer Sphinx), that creature still gets a +1/+1 counter or haste."

**Recommendation: confirm. Confidence: high.** 614.6 puts the modified event in the replaced event's
place, so it is simultaneous with the rest, and the ruling shows the consequence.

#### 109. `full-text-undefined-mana-cost`

**Question.** Volrath's Shapeshifter has the "full text" of the creature card on top of your graveyard.
If that card is Dryad Arbor, which has no mana cost, what are the Shapeshifter's mana cost and color?
You decided this on Nov 5: it keeps its own {1}{U}{U} and takes Dryad Arbor's green color indicator, so
it is blue and green. The independent layers reference later showed a third reading that you weren't
offered.

**The reading you didn't see.** Having the full text of a card with no mana cost leaves the Shapeshifter
with no mana cost: mana value 0, and only green.

> CR 612.6: "This changes not just the text that appears in the object’s text box and type line, but also changes the text that represents its name, mana cost, color indicator, power, and toughness."
>
> Volrath's Shapeshifter (2004-10-04): "If the top card in the graveyard has any other undefined characteristics, then those characteristics are not acquired and the shapeshifter uses the characteristic from its own card."

**Recommendation: confirm your decision. Confidence: medium.** The ruling speaks to exactly this case:
a characteristic the card doesn't define "is not acquired". The argument against is that the ruling is
older than rule 612.6, which could be read as replacing the mana cost with nothing.

#### 110. `keyword-cost-instruction-casts-that-way`

**Question.** The Face of Boe lets you cast a spell with suspend and "pay its suspend cost rather than
its mana cost". If a future card said the same of evoke or overload, would the spell count as evoked or
overloaded, or would you only pay that amount?

> Oracle, The Face of Boe: "You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost."

**The engine now.** It counts: an evoked creature would be sacrificed as it enters. Suspend is different,
because its cost isn't a cost to cast the spell, so The Face of Boe's spell is simply cast.

> CR 702.74a: "“When this permanent enters, if its evoke cost was paid, its controller sacrifices it.”"

**Recommendation: confirm. Confidence: high.** Those keywords ask only whether the cost was paid. No
printed card reaches this today.

#### 111. `life-totals-and-life-stakes-bounded` (a deviation from the rules)

**Question.** May the engine cap life totals at about 2.1 billion, and Game of Chaos's doubling stakes at
about 1.07 billion? The rules have no limit.

> Oracle, Game of Chaos: "Double the life stakes with each flip."

**Recommendation: confirm. Confidence: high.** Only thirty or so flips of Game of Chaos in a row, or an
unbounded life combo, gets there. Before the cap, such a life gain crashed or turned negative.

#### 112. `one-of-each-quality-may-repeat-an-object`

**Question.** Noxious Vapors: each player "chooses one card of each color" from their hand and discards
the other nonland cards. May one white-blue card be both the white card and the blue card?

> Oracle, Noxious Vapors: "Each player reveals their hand, chooses one card of each color from it, then discards all other nonland cards."

**The engine now.** Yes, if the player wants (they then keep fewer cards).

**The alternative.** Different cards must be chosen where the hand allows it.

> Cataclysm (2004-10-04): "If you control a permanent with more than one type, you can choose that same permanent for more than one of the choices if you want to. This makes it possible to select an artifact creature as both your artifact and creature, and then select a land and thereby keep only two cards."

**Recommendation: confirm. Confidence: high.** Noxious Vapors has no rulings, but Cataclysm is built the
same way and its ruling answers the question.

#### 113. `put-onto-the-battlefield-flipped-any-card`

**Question.** A Clone copying Homura dies: "return it to the battlefield flipped". Clone isn't a flip
card. Does it come back flipped?

> Oracle, Homura, Human Ascendant: "When Homura dies, return it to the battlefield flipped."

**The engine now.** Yes. It looks like Clone, but if it enters as a copy of Homura, it is Homura's Essence.

**The alternative.** "Flipped" means nothing for a card that isn't a flip card, so it enters unflipped.

> CR 110.5: "Each permanent always has one of these values for each of these categories."
>
> CR 110.5b: "Permanents enter the battlefield untapped, unflipped, face up, and phased in unless a spell or ability says otherwise."
>
> CR 110.5c: "A permanent retains its status until a spell, ability, or turn-based action changes it, even if that status is not relevant to it."

**Recommendation: confirm. Confidence: high.** Any permanent can be flipped (110.5), and here an ability
says so (110.5b).

#### 114. `destruction-replacements-before-zone-change-replacements`

**Question.** A creature with a regeneration shield would be destroyed while Kalitas would exile it if it
died. Does its controller get to choose which applies first?

**The engine now.** No choice: "would be destroyed" effects (regeneration, shield counters, umbra armor)
come before "would die" effects. The creature regenerates.

**The alternative.** Offer both. The creature still regenerates whichever is chosen first.

> CR 616.1g: "While following the steps in 616.1a–f, one replacement or prevention effect may apply to an event, and another may apply to an event contained within the first event. In this case, the second effect can’t be chosen until after the first effect has been chosen."
>
> CR 701.8a: "To destroy a permanent, move it from the battlefield to its owner’s graveyard."
>
> Annihilating Fire (2012-10-01): "The creature can still regenerate."

**Recommendation: confirm. Confidence: high.** Going to the graveyard is part of being destroyed, so
616.1g fixes the order, and the outcome is the same either way.

## Corrections to make in the register (nothing to decide)

Writing rows 63–107 turned up mistakes and gaps in the register entries. They will be fixed together with
your answers.

- Row 63: names no printed card, but Xu-Ifit, Osteoharmonist with Tayam, Luminous Enigma raises it; three rulings missing.
- Row 67: twelve "affect only the declaration of attackers" rulings and Portal Mage's missing. Separately, the
  engine doesn't let a creature that enters attacking choose The Aetherspark ("can't be attacked"); that has no entry
  of its own and should be looked at again.
- Row 68: five rulings about creatures with "unpaid costs to block" missing.
- Row 70: Giant Ambush Beetle's ruling missing. Row 71: CR 101.4 and Thrasta's ruling missing.
- Row 73: misses the common case (Evil Twin copying a Vesuvan Doppelganger), which also needs a test.
- Row 74: understates how often it comes up (Ratadrabik with legendary back faces).
- Row 75: names Firebender Ascension by mistake; CR 113.7, 109.1 and 113.1c and Fecundity's ruling missing.
- Row 79: says the CR names only the "unless" wording; CR 118.12a says the two wordings mean the same.
- Row 80: CR 608.2c missing.
- Rows 82 and 83: the Mending Hands example of CR 801.13b missing; row 83 also misses five affected cards.
- Row 85: the Siege ruling needs an entry in `docs/RULING_DISCREPANCIES.md` if you keep the engine's reading;
  CR 904.2 and Azure Fleet Admiral's ruling missing.
- Row 86: says only three rulings speak of losing "no life"; Essence Harvest's and others do too; CR 810.9h missing.
- Row 87: names Warp World by mistake; CR 603.6d missing.
- Row 88: Chains of Mephistopheles', Narset's and Leovold's rulings and Reed Richards missing.
- Row 100: Pelt Collector is affected too; three rulings missing.
- Rows 103 and 104: the rulings on discards whose destination is replaced (Obstinate Baloth, Nephalia Academy, Rest
  in Peace) missing. In the engine, "if you played a land this turn" (River of Tears) differs between row 104's two cases.
- Rows 105–107: Bombardment's, Topography Tracker's, Pyroclast Consul's, Illithid Harvester's and Cyber
  Conversion's rulings missing.
- Row 89: Primeval Spawn's rulings and CR 614.17d missing. Row 90: Archelos, Lagoon Mystic's ruling missing.
- Row 91: says no ruling tells whether the moves are simultaneous; Collision of Realms' does.
- Row 92: the CR's own Worship example (120.4d) missing; with it the entry can be marked decided by the rules.
- Row 93: says no ruling speaks to several sources at once; Ob Nixilis, Captive Kingpin's does.
- Row 94: CR 615.13 missing. Row 96: Eluge's and the converge rulings missing.
- Row 98: Seven of Nine now has six rulings and is legal in most formats; `docs/DEFERRED.md` says it isn't. That
  changes with the data refresh (row 55).

## How this brief was made

Rows 1–62 come from the first brief. Their quotations were checked again against today's rules and register, five rule
numbers were corrected, and rows whose entry or situation has changed say so. Rows 63–107 were written by five separate
agents, each told to judge the question from the rules, the Oracle texts and the rulings rather than endorse the
entry, and to search for rulings the entry had missed. The coordinator then read every new section. Nothing was run in the
engine for this brief: "The engine now" comes from the register, its tests and the code.

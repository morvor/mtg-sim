# Investigator I: results (questions I1, I2, I3)

Blind investigation, 2027-01-01. Sources read: the CR of 2026-11-06, Oracle texts and rulings in data/, Wizards' release notes and
bulletins (magic.wizards.com), Gatherer pages, Bluesky posts of rules staff (public.api.bsky.app), rule history
(api.academyruins.com), judge forum 73, judge blogs, Cranial Insertion. Nothing forbidden by the brief was read. Scripts: scripts-I, downloads: dl-I.

Short names used below
- **MBC notes** = Mystery Booster Commander Edition Release Notes, compiled by Eric Levine (rules manager), published 2026-08-03,
  <https://magic.wizards.com/en/news/feature/mystery-booster-commander-edition-release-notes>; same words on Gatherer dated 7/29/2026
  (<https://gatherer.wizards.com/MBC/en-us/21/chira-all-in>). Scryfall's file in data/ doesn't have them yet.
- **Tabak** = Matt Tabak on Bluesky (Wizards staff, former rules manager, by his own word not on the rules team now: strong evidence, not a ruling).

---

## I1 (id 164) Chira, All In

Oracle: "Whenever you discard one or more cards at random, select one or more targets at random, choose one or more modes at random, flip one or
more coins, or roll one or more dice, put a +1/+1 counter on Chira and create a tapped Treasure token."

The only official words on the card (MBC notes, whole): "Chira's ability will trigger only when an effect instructs you to flip one or more
coins, roll one or more dice, or take one of the other listed actions at random. You can't decide to discard a card at random when you're
simply instructed to discard a card in order to get Chira's ability to trigger."

### Question 1a: do costs, announcements, turn-based and special actions count?

**Reading A (every such act the game tells you to do counts, whatever asks for it).**
- Text of the card: no word "effect". CR 603.2: "Whenever a game event or game state matches a triggered ability's trigger event, that ability
  automatically triggers." CR 118.1: "To pay a cost, a player carries out the instructions specified by the spell, ability, or effect that
  contains that cost."
- Die as a cost: official ruling on Clay Golem (2021-07-23): "You can activate Clay Golem's first ability even after it has become monstrous. ...
  you will roll a die to activate the ability, which may cause abilities of other permanents to trigger." The cards it meant have exactly Chira's
  words ("Whenever you roll one or more dice": Brazen Dwarf, Feywild Trickster, Vrondiss, Barbarian Class).
- Planar die: CR 706.7 and 901.9d: "rolling the planar die will cause any ability that triggers whenever a player rolls one or more dice to
  trigger." The ordinary planar roll is a special action (116.2i, 901.9), not an effect. So the CR itself contradicts a literal "only an effect".
  The Unfinity rulings (2022-10-07, on 22 cards, e.g. Celebr-8000) say the same: "it will trigger whenever you roll any die, including the planar die."
- Visiting Attractions: CR 701.52a "To roll to visit your Attractions, roll a six-sided die ..." (turn-based action, 505.5, 703.4g). Official
  rulings on Dee Kay, Finder of the Lost (2022-10-07): "It doesn't matter why you rolled a die ..." and "If you roll a 2, a 4, or a 6 while
  rolling to visit your attractions ... you choose the order in which those abilities and Dee Kay's ability go on the stack."
- Coins as a cost: Karplusan Minotaur ("Cumulative upkeep—Flip a coin"; ruling 2006-07-15): each flip so paid sets off the "win"/"lose a flip"
  abilities.
- Discards as a cost: rulings on Rielle, Surly Badgersaur, Brallin (2020-04-17), Bone Miser (2025-02-07): "If you discard a card as a cost to cast
  a spell or activate an ability, [the] triggered ability resolves before that spell or ability". Only texts that demand a cause
  (Guerrilla Tactics, Psychic Purge: "When a spell or ability an opponent controls causes you to discard") leave costs out (rulings 2004-10-04).
  Turn-based discards count too: Rielle, 2020-04-17: "If the first time you discard cards during your turn is due to having too many cards in hand
  during your cleanup step, you'll draw that many cards."
- Random targets and modes are never chosen by a resolving effect, except when something "reselects" (Grip of Chaos, Chef's Kiss). Goblin Test
  Pilot (2013-04-15): "The target is chosen at random as part of activating the ability." Umaro and Summon: Magus Sisters (2025-06-06), Outlaws'
  Merriment (2019-10-04): "As you put [the] triggered ability on the stack, you choose a mode at random." With "effect" taken literally Chira's
  clause "choose one or more modes at random" would do nothing at all (only the playtest card A Chaotic Night in Vegas picks a "mode" at random
  while resolving) and "select one or more targets at random" nearly nothing.
- "Effect" in such notes is loose: CR 706.1 itself says "An effect that instructs a player to roll a die will specify ..." for all die rolls; the
  Unfinity notes (2022-10-07) word the same warning "Something in the game must tell you to roll a die. If you roll a die for any other reason
  ... that roll doesn't count." The second sentence of Chira's note shows the same purpose: you can't make a choice random on your own.
- Simon Matthee (retired judge, blog The Name of the Rule, 2026-11-14,
  <https://blogs.magicjudges.org/nametherule/uub-mbc/>) about this very note: "That is incorrect. The ability's trigger condition doesn't mention
  effects, so Chira's ability triggers whenever any of the listed things happen ... It could be as part of an effect, but it could also happen
  while a spell is cast, an activated ability is activated, or a triggered ability is put onto the stack, or as part of a special action, a
  state-based action, or a turn-based action." (A judge's opinion, no authority.)

**Reading B (only effects in the sense of CR 609.1; costs, announcements, turn-based and special actions don't count).**
- For: the literal words "only when an effect instructs you" of the release note; CR 609.1 "An effect is something that happens in the game as a
  result of a spell or ability." A newer note on the card itself would go before older notes on other cards.
- Against: everything above; above all 706.7/901.9d, which no release note can overrule, and the dead clause about modes.

**Verdict 1a**
| Event | Triggers? | Status |
|---|---|---|
| planar die (special action or effect) | yes | SETTLED: CR 706.7, 901.9d (99%) |
| roll to visit Attractions | yes | SETTLED: CR 701.52a with the Dee Kay rulings (97%) |
| die rolled as a cost (Clay Golem) | yes, before the ability resolves | SETTLED by the Clay Golem ruling (96%) |
| random discard as a cost (Sonic Burst) | yes, before the spell resolves | LIKELY 94% |
| random targets / modes while putting on the stack (Goblin Test Pilot, Cult of Skaro) | yes, goes on the stack above that ability | LIKELY 96% |
| a die rolled, or a card shuffled, only to carry out a random choice | no separate trigger for the die | LIKELY 95% (Unfinity note above; Goblin Test Pilot ruling suggests rolling a die for the choice) |

History: the Un-set FAQs of 2017 and 2020 still said the planar die doesn't count ("Die rolls that can't have a numerical result, such as the
planar die roll, don't count", <https://magic.wizards.com/en/news/announcements/unstable-faqawaslfaqpaftidawabiajtbt-2017-12-06>); CR 706.6 (now
706.7) and 901.9d came with Adventures in the Forgotten Realms (2021-07), and the Unfinity notes (2022) say "This is a change from previous Un-
rules." 706.7 has been edited once since (Unfinity), without a change to this sentence.

### Question 1b: how often?

- "One or more" counts once per event, however many coins, dice, cards or targets it has: CR 603.2c, 608.2f ("In most cases, each such action is
  processed simultaneously"). Official model with the same words: Laelia, the Blade Reforged ("Whenever one or more cards are put into exile from
  your library and/or your graveyard, put a +1/+1 counter on Laelia"), rulings 2024-06-07: "The last ability triggers only once for each time cards
  are put into exile ..., no matter how many cards were exiled at the same time."
- **"Until" loops: once per repetition.** The same rulings: "If a player is instructed to exile cards from their library "until" a certain event
  occurs ..., that player exiles those cards one at a time. Laelia's last ability will trigger that many times." (Same for The Heron Moon,
  2024-11-08.) "Flip a coin until you lose a flip" has the same form: the next flip exists only after the last one was lost or won. Also
  Valgavoth's Onslaught (2024-09-20): manifested "one at a time ... an ability that triggers "Whenever one or more creatures enter" would trigger
  once for each event."
- "For each" flips and cumulative upkeep are one event: Tabak, 2026-12-16, asked about Fighting Chance and Karplusan Minotaur with Chira and
  Edgar: "In that context, "for each" is a counting mechanism. The coin flips are simultaneous, and Edgar will see them all."
  <https://bsky.app/profile/wotcmatt.bsky.social/post/3n4sgjf7xxk2y>; 2026-06-23: "All costs are paid at the same time, so the cost becomes "flip
  three coins," etc." <https://bsky.app/profile/wotcmatt.bsky.social/post/3mowdjupbgs2t>.
  (Older words that flips are made one by one: Karplusan Minotaur 2006-07-15 "Once you start to flip, you can't stop; you must continue until all
  flips are made" concern win/lose abilities and describe calling each flip.)
- "Roll again" in a results table (706.3c) is a further roll and a further trigger; an ignored or rerolled die is none (706.6; Unfinity notes "If a
  die is rerolled, the original roll essentially never happened"). Flay (discard at random, then another unless they pay) is two events.
- A random mode and a random target of one ability are chosen in different steps (601.2b, 601.2c; Magus Sisters ruling: the mode "is made before
  targets are chosen"): two events, two triggers (about 88%; no source treats it).

**Verdict 1b**: one trigger per simultaneous batch; one per flip for "until you lose a flip". LIKELY 96% (deciding source: the Laelia rulings).

### Question 1c: who selects for Grip of Chaos?

- Grip of Chaos ("Whenever a spell or ability is put onto the stack, if it has a single target, reselect its target at random."): the instruction
  is carried out by the controller of Grip's triggered ability (CR 608.2c "The controller of the spell or ability follows its instructions in the
  order written"; 608.2d), not by the controller of the spell whose target changes. Ruling 2004-10-04: "You determine the new target when this
  ability resolves". Chef's Kiss (2021-06-18) speaks to its controller the same way: "you must reselect the targets at random."
- So Chira triggers for the player who controls Grip of Chaos (and Chira), once as each Grip ability resolves, for anybody's spells and abilities;
  it doesn't trigger for the spell's controller. Grip's reminder text "(Select from among all legal targets.)" is where Chira's word "select"
  comes from. Against: targets are normally chosen by the spell's controller (601.2c), but that rule is about casting.
- Loose end, not treated anywhere: only the original target is legal. "If there are no other legal targets, it keeps its target" (2004-10-04);
  selecting from one is still an instruction to select at random, so I'd still trigger (80%).

**Verdict 1c**: Grip's controller. LIKELY 96%.

### Test situations
1. Chira (3/3), Sonic Burst cast with two other cards in hand. A: Chira's trigger resolves first: 4/4 and one tapped Treasure while Sonic Burst is
   on the stack. B: 3/3, no Treasure. Devastating Dreams with X=3: one trigger.
2. Chira and Clay Golem, {6}, roll a d8: A: 4/4 and a Treasure before the monstrosity; B: nothing.
3. Chira and Goblin Test Pilot, {T}: A: one trigger on activation (none when it resolves); B: none at all. Cult of Skaro attacks: A: one.
4. Planechase, planar die as a special action: 4/4 and a Treasure, whatever face comes up. An Attraction in the precombat main phase: the same.
5. Goblin Traprunner attacks (three coins at once): one trigger. Crazed Firecat enters, win, win, lose: three triggers (Chira 6/6, three
   Treasures); counted as one event it would be 4/4 and one. Hymn to Tourach on Chira's controller: one.
6. You control Grip of Chaos and Chira, an opponent casts Lightning Bolt at you: when Grip's ability resolves, one trigger for you. The opponent
   controls Grip, you control Chira and cast Lightning Bolt: none.


---

## I2 (id 165) Võx, Child of the Collective

Oracle: "When Võx enters and at the beginning of your first main phase, the next artifact creature spell and the next Spacecraft spell you cast this
turn have undaunted. (They cost {1} less to cast for each opponent.)"

**No official source treats the question.** The card's only note, in the Star Trek Release Notes (Eric Levine, last modified 2026-11-04,
<https://magic.wizards.com/en/news/feature/star-trek-release-notes>) and on Gatherer (10/7/2026,
<https://gatherer.wizards.com/TRC/en-us/54/vox-child-of-the-collective>), is the general one on total cost. The Star Trek update bulletin says nothing
on it. Nothing found in the staff Bluesky feeds, judge forum 73, Cranial Insertion, blogs.magicjudges.org, or Board Games Stack Exchange (by its API).

**No printed card can be that spell.** Every nontoken Spacecraft in data/ is "Artifact — Spacecraft" and a creature only on the battlefield (through
station); the only artifact creature Spacecraft is a token (Spacecraft Illusion, U.S.S. Stargazer). I found no effect that makes a Spacecraft
*spell* a creature spell, or a creature spell a Spacecraft. This is probably why there is no note; a test needs a custom card.

### The rules
- 611.2f (since Unfinity, 2022-10, never changed): "Some spells and abilities generate a continuous effect that modifies the characteristics of the
  next spell a player casts, the next spell that fulfills certain conditions ... These effects do not begin immediately. Rather, they begin to apply
  at the time that player next puts an appropriate spell on the stack, and they apply to that spell." 601.2a says the same from the spell's side.
- 702.125a "This spell costs {1} less to cast for each opponent you have." 702.125c "If a spell has multiple instances of undaunted, each of them
  applies." So the number of instances matters: two instances take off twice as much.

### Readings
**A. Two instances, both "next" used up.** The spell is the next artifact creature spell and also the next Spacecraft spell; each phrase gives it
undaunted, and 702.125c applies both.
- For: cast separately, the two spells get undaunted at two different times, so under 611.2f ("they begin to apply at the time that player next puts
  an appropriate spell on the stack, and they apply to that spell") there have to be two effects, or one with two beginnings. Two effects that each
  grant the keyword would give two instances.
- For: several grants do add up when they come from several abilities or resolutions. Don & Raph, Hard Science 2026-01-27: "a single noncreature
  spell might have multiple instances of affinity for artifacts. Those abilities are cumulative"; Sloppity Bilepiper and Dark Apostle 2022-10-07:
  "will have that many instances of cascade". But those are several resolutions, not one.
- For, weakly: where a card states two amounts or has two parts, an object that fits both counts twice: Dauntless Dourbark 2007-10-01 ("the number of
  Forests you control plus the number of Treefolk you control": "will be counted twice"), Ulasht 2006-02-01 ("provide two +1/+1 counters").
  Võx has one predicate ("have undaunted"), not two.

**B. One instance, both "next" used up.** One instruction says that certain spells have undaunted; this spell is among them, so it has it.
- For: this is how Wizards has ruled every sentence of the form "X and Y [have / cost] Z" that I found, for 22 years and in the same product:
  - Gagh Slinger (Star Trek Commander, 2026-10-07; "Klingon spells and Warrior spells you cast cost {1} less to cast."): "Spells you cast that have
    both types cost {1} less to cast, not {2} less."
  - Saruman, the White Hand (2023-06-16; "Goblins and Orcs you control have ward {2}."), the closest in form since it counts *instances of a granted
    keyword that would add up*: "A creature that is both a Goblin and an Orc still only gets one instance of ward {2} from Saruman, the White Hand's
    last ability." Radagast, Wizard of Wilds (2023-06-16), the same for ward {1}.
  - The same for the Bannerets (2008-04-01, 2024-11-08), Herald of War (2012-05-01), The Destined Warrior (2025-10-02, "applies only once to any
    spell"), and the Familiars (Stormscape, Sunscape, Thornscape, Thunderscape 2004-10-04: "you pay {1} less, not {2} less"; Nightscape 2022-12-08).
- The opposite result appears only where the card has separate sentences or abilities (Grand Arbiter Augustin IV 2006-05-01 "{2} less"; the Lieges
  2008 "The abilities are separate and cumulative"; Fists of the Demigod 2008-05-01 "it will get both bonuses").
- For, weakly: the reminder text states the saving once, "They cost {1} less to cast for each opponent" (no rules force, 207.2).
- Against: those are static abilities describing *classes* of objects, which make one union. Võx names two single objects, each with its own "next".
  No ruling covers that form.

**C. One instance, and the other "next" stays open for a later spell.**
- For: only a distant analogy, Kaalia, Zenith Seeker 2019-07-12 ("If a card has more than one of these types, you choose which type it counts as"),
  where cards fill slots ("an Angel card, a Demon card, and/or a Dragon card").
- Against: 611.2f gives no choice. The effect applies when the player "next puts an appropriate spell on the stack", and the spell is appropriate for
  both. Afterwards a second Spacecraft spell isn't "the next Spacecraft spell you cast this turn". Alania, Divergent Storm has the same structure for
  "first" ("the first instant spell, the first sorcery spell, or the first Otter spell"): one spell can be the first of two kinds.

### The same sentence elsewhere
Only Smoldering Stagecoach has it: "the next instant spell and the next sorcery spell you cast this turn each have cascade." Its notes (Outlaws of
Thunder Junction Release Notes, Levine, 2024-03-07) don't treat a spell that is both. No real card is such a spell either (all 22 fuse cards
have halves of one type; only the playtest card Smelt // Herd // Saw mixes them). The Warhammer 40,000 notes (Dunks, 2022) explain the single form:
"the next spell you cast gains cascade as you begin to cast it by putting it on the stack". Võx lacks Stagecoach's "each"; I give that no weight.

### Verdict
- **How many instances: LIKELY one (B), about 67%.** A 28%, C 5%. No source decides it. The best evidence is the Saruman ruling (one granted keyword,
  one instance, for a creature that fits both halves) with the Gagh Slinger ruling from the same release notes as Võx. The gap is the "next ... and the
  next ..." form, which those rulings don't have.
- **Does a later artifact creature or Spacecraft spell this turn have it: no, LIKELY 95%** (A and B agree; 611.2f).
- Not in doubt: if both of Võx's triggers resolve in one turn before the spell (Võx put onto the battlefield in your upkeep, then your first main
  phase), there are two grants, so two instances, even for an ordinary artifact creature spell (Don & Raph ruling): 97%.

### Test situations
Four-player game, so three opponents. Custom card "Artifact Creature — Spacecraft", {6}. Võx's ability has resolved once this turn.
1. Cast the custom spell: B and C: total cost {3}. A: {0}. (Two-player game: B {5}, A {4}.)
2. Then, the same turn, Solemn Simulacrum ({4}): A and B {4}; C {1}. Or U.S.S. Stargazer ({3}): A and B {3}; C {0}.
   (Under C only the one of these two whose "next" was left open gets the discount.)
3. Control: first Solemn Simulacrum, then U.S.S. Stargazer: {1} and {0} in every reading. A second artifact creature spell: full cost.
4. Control: both triggers resolved this turn, then a {7} artifact creature spell: {1} (two instances), in every reading.

---

## I3 (id 166) Yume, Chronicler of Valor, with a spell that has assist of its own

Oracle: "The first spell you cast during each of your turns has assist. When you cast that spell, if another player spent mana to cast it, you and
that player each draw a card. (As you cast a spell with assist, you may choose another player. They may pay some or all of the generic mana in the
spell's cost.)" Charging Binox: {7}{G}, "Assist (Another player can pay up to {7} of this spell's cost.)", trample.

**No official source treats two instances of assist.** Yume is the first card that grants assist, so before October 2026 no spell could have it twice.
The three notes on Yume (MBC notes; Gatherer 7/29/2026, <https://gatherer.wizards.com/MBC/en-us/6/yume-chronicler-of-valor>) cover revealing the card
and discussing payment, generic mana only, and "mana of any type". The same document does treat several instances of other keywords (shadow and
lifelink "are redundant", flashback "you may choose any"), not of assist. The MBC update bulletin and the rules blog say nothing on it. Nothing in
staff Bluesky feeds, judge forum 73 (topic 43728 is only about backing out), Board Games Stack Exchange (question 59021, the same) or mtg.wiki.

### The rules
- 113.2c: "If an object has multiple instances of the same ability, each instance functions independently. This may or may not produce more effects
  than a single instance; refer to the specific ability for more information."
- 702.132a, the only subrule, unchanged since Battlebond (2018, then 702.131a; <https://api.academyruins.com/cr/trace/702.132a>): "Assist is a static
  ability that modifies the rules of paying for the spell with assist (see rules 601.2g-h). If the total cost to cast a spell with assist includes a
  generic mana component, before you activate mana abilities while casting it, you may choose another player. That player has a chance to activate
  mana abilities. ... Before you begin to pay the total cost of the spell, the player you chose may pay for any amount of the generic mana in the
  spell's total cost."
- The neighbours that help pay all have a line of their own: convoke 702.51d, delve 702.66c, improvise 702.126c, each "Multiple instances of ... on
  the same spell are redundant." Assist has none.

### Question 3a: may two different players help?
**A. Yes, one per instance.**
- For: 113.2c sends us to the specific ability, and each instance of it says "you may choose another player" and "the player you chose may pay for any
  amount". Applied twice that is two choices. No rule limits a spell to one helper; the limit comes only from a single instance choosing one player.
- For: a second convoke, delve or improvise adds nothing by nature, since one instance already covers every mana ("For each generic mana in this
  spell's total cost, you may ..."; Wand of the Worldsoul 2023-04-14: convoke again "doesn't have any real benefit"). One assist doesn't cover every
  player, so a second one does add something, and the CR doesn't call it redundant.
- For: optional payment keywords count each instance (replicate 702.56b, conspire 702.78b, casualty 702.153b, squad 702.157b, offspring 702.175b: "each
  is paid separately"). But they say so, and assist doesn't.
**B. No, the second instance is redundant.**
- For: the form of the definition. 702.132a doesn't say "Assist means '...'"; it says assist "modifies the rules of paying for the spell with assist"
  and then describes casting "a spell with assist". Six other keywords in play are defined as modifying rules (double strike, first strike, trample,
  vigilance, banding, phasing), and the CR calls all six redundant. Assist is the only one without a line (partner aside, which is for deck building).
  The gap may be an oversight, because two instances were impossible when the rule was written.
- For: everything is worded for one helper: the glossary ("lets another player help you pay"), all reminder texts, Yume's "another player ... that
  player", the mechanics article (Matt Tabak, 2018-05-21, <https://magic.wizards.com/en/news/feature/battlebond-mechanics-2018-05-21>: "you choose
  another player"), and All-Star Kicker (Mystery Booster 2: "You and up to one other player").
- For, unofficial: Cranial Insertion, 2018-06-11 (<https://www.cranial-insertion.com/article/2686>): "Can I have multiple players help me cast my
  assist spell?" Answer: "Nope, only one other player can help you cast it." It is about one instance; two weren't possible then.
- Against: silence isn't redundancy. More than half of the keyword entries (116 of 195) have no line on several instances (kicker, ward,
  exalted ...), and 113.2c is the default.

**Verdict 3a**: two different players may help, LIKELY about 73%; redundant 27%. Deciding rule: 113.2c with the text of 702.132a. An official line
could easily go the other way, so mark it as a judgment call.
Details under A, from the rules' wording only: both are chosen before you activate mana abilities; together they can pay at most the generic {7}; you
pay {G}; choosing the same player twice adds nothing. In which order the two pay isn't stated (by analogy with 101.4, turn order).

### Question 3b: how often does Yume trigger?
Once. The trigger event is "When you cast that spell", which happens once (601.2i), and "An ability triggers only once each time its trigger event
occurs" (603.2c). "If another player spent mana to cast it" is a condition (603.4), not an event for each helper. LIKELY 96%.
It doesn't matter whose assist was used: mana paid through Binox's own assist is also mana "another player spent". Simon Matthee (retired judge, blog,
2026-11-14, <https://blogs.magicjudges.org/nametherule/pra-mbc/>): "any spell another player helped to cast should trigger the triggered ability,
whether or not the assist ability granted by Yume was used". They also point out that the one-paragraph text is awkward under 603.11 and 607.2h.

### Question 3c: who draws if two helped?
1. **You one card, each helper one card: about 78%.**
   - You draw once. Same construction, ruled: Tinybones, Trinket Thief ("if an opponent discarded a card this turn, you draw a card and you lose 1
     life"), 2020-06-23: "has you draw just one card and lose just 1 life, no matter how many opponents discarded cards". Clackbridge Troll ("any opponent
     may sacrifice a creature of their choice. If a player does, tap this creature, you gain 3 life, and you draw a card"), 2019-10-04: "you don't gain
     more life or draw more cards if more than one creature was sacrificed". Likewise Desecration Demon 2024-11-08, Reservoir Kraken 2022-04-29.
   - "That player" is anyone who meets the condition: Orzhov Advokist ("If a player does, creatures that player controls can't attack you ...") binds
     every player who accepted. Compare 607.3: where "the exiled card" turns out to be several, "the ability refers to each of the exiled cards".
2. You and only one of the helpers, since "that player" is singular: about 17%. No rule says who would choose (by analogy with 607.3's last sentence,
   Yume's controller).
3. You one card per helper: about 5%. Contradicted by Tinybones and Clackbridge Troll; Wizards writes "For each player who ..., you and that player
   each ..." when it means this (Master of Ceremonies).
Where Wizards expects several players it writes the plural (Zurzoth, Chaos Rider: "you and those players each draw a card"). Yume's singular suggests
that its text was written with one helper in mind, which is also slight support for B in 3a.
Order of the draws: active player first, then turn order (121.2c).

### Test situations
Four players P0 to P3. P0 controls Yume, it is P0's turn, and Charging Binox ({7}{G}) is P0's first spell.
1. P1 pays {3}, P2 pays {4}, P0 pays {G}. A: legal; one Yume trigger on the stack above Binox; P0, P1 and P2 draw one card each, P3 none.
   B: illegal; P0 may choose P1 or P2, not both, and with P1 paying {3} P0 has to pay {4}{G}.
2. Only P1 helps, through either instance: one trigger; P0 and P1 draw one each. The same in A and B, so safe to assert.
3. Without Yume, or with Binox as P0's second spell of the turn: one helper, no trigger. Safe.
4. Nobody helps: no trigger. Safe.
5. First spell without assist of its own (Solemn Simulacrum, {4}) with Yume: one helper, up to {4}. Safe.

---

## Left unread or refused
- askjudge.app: its robots.txt shuts out ClaudeBot, anthropic-ai and Claude-Web. Only robots.txt was read.
- Sites on the project's leave-alone list that turned up in searches were not opened: draftsim.com, mtgsalvation, mtg.fandom.com, mtgnexus,
  mtgdecks.net, mtgassist, cardsrealm, themanagrove. For I3, a search summary says that a Draftsim article lets a different player help for each
  instance of assist. I have not read it, and it has no standing.
- YouTube: Gavin Verhey's short on assist ("This mechanic could use some help", 2026-11-17, found through mtg.wiki). The page has no description, and
  captions lie under /api/, which robots.txt disallows, so what is said in it is unknown to me.
- Pages of other Magic programs on GitHub turned up in searches and were not opened.
- The repository was not changed, and none of the files the brief forbids was read.

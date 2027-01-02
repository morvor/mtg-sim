# Engine gap inventory (mtg-sim)

Base: `85f020d` (branch claude/mtg-rules-engine-lkr27h). Sources: 787 `remaining_gaps` lines from
implementer/reviewer journals (`journal-gaps.txt`, a superset of the 508 lines in `reported-gaps.txt`),
engine source comments, `docs/*-exemptions/*.tsv`, the owner's list of known gaps, and spot reads of the
code. Every gap below was checked against the current code (file:line evidence). Card support was
checked with `mtg-tools unsupported --card` (binary built from main+S30, i.e. a few commits behind HEAD;
where it mattered the code was read directly). "UNS" = the card's line is reported unsupported today. Note:
that command silently skips cards that are legal in no format (ante cards, Un-cards, planes) and needs the
full "A // B" name of split/flip/double-faced cards; such cards were checked by reading the code instead.

Out of scope by owner decision: Contraptions, host/augment. Parse-only gaps (phrases the compiler doesn't
recognise but the engine could execute) are not listed as gaps; see "Dropped" at the end.

Size: S = < 1 day, M = 1-3 days, L = > 3 days for one engineer-agent.

Summary: 33 gap entries (G01-G33) covering about 75 distinct confirmed engine gaps, grouped into 14 work
items (`gap-items.json`, briefs in `items/<slug>.md`). Sections below are in work-item priority order.

---

## Index: gaps by work item

| Work item (priority order) | Gaps |
|---|---|
| 1. `gap-effect-language` | G29 Conditional and open-ended repetition ("repeat this process"), G22 Tokens whose power/toughness is a value ("create an X/X ... token, where X is ...") |
| 2. `gap-activation` | G03 Activated-ability cost modification is incomplete, G04 Permissions to activate abilities outside their normal timing or limits |
| 3. `gap-cast-permissions` | G18 Play/cast grants from resolved effects are too coarse, G31 Choosing which permission a cast or land play uses; per-type permissions, G21 Foretell from exile only offers the front face |
| 4. `gap-trigger-timing` | G09 Trigger conditions are checked after the whole resolution, not immediately after each event, G13 Keyword parameters that vary ("bushido X") are frozen when the trigger triggers, G30 "Except the first one they draw in each of their draw steps" |
| 5. `gap-targeting` | G06 Target constraints across several targets (group requirements), G07 Exact target counts that depend on choices (multikicker, "X target creatures") |
| 6. `gap-event-causes` | G08 Who put counters, and counters put as a cost vs. by an effect, G16 Events don't record what caused a destruction or a counter |
| 7. `gap-spell-costs` | G01 Alternative costs offered by other objects ("rather than pay the mana cost for spells you cast"), G02 Optional/choice additional costs and flash-for-cost granted to classes of spells by other objects, G20 Cost parts that look only at your own zones |
| 8. `gap-zone-moves` | G28 Auras attached to (or targeting) cards outside the battlefield, G23 "Instead" zone-change replacements drop all destination details, G24 Fabricate ignores counters being prevented |
| 9. `gap-simultaneity` | G10 "Each player ..." effects run one player at a time instead of choices-then-simultaneous, G25 "Shuffle ... into their library" doesn't shuffle when there's nothing to shuffle in |
| 10. `gap-mana-payment` | G05 Paying costs: X restrictions and alternative ways to pay mana symbols, G19 Mana: spend triggers for abilities, symbol-type restrictions, player mana abilities |
| 11. `gap-ability-grants` | G11 Gaining the activated (and triggered) abilities of other objects, G12 Losing or targeting by part of a keyword: one protection/landwalk instance; "hexproof from" abilities, G15 Linked abilities that refer to the player or object a previous ability affected (CR 607.1) |
| 12. `gap-rule-statics` | G14 Rule-modifying statics the engine has no representation for |
| 13. `gap-combat` | G17 Combat declarations and as-though permissions |
| 14. `gap-variants-misc` | G26 Grand Melee and range-of-influence fidelity, G27 Commander eligibility ignores abilities that work outside the game, G33 Ante: anteing a permanent and exchanging ownership, G32 Small rules-fidelity bugs |
| gaps-inventory (Dec 2) | GI01–GI30: the confirmed gaps recorded since Nov 10, in "Inventory since Nov 10" below (GI01–GI06 on verified cards, fixed first) |

## 1. gap-effect-language: Effect language: open-ended repetition and tokens with value-defined power/toughness

### G29. Conditional and open-ended repetition ("repeat this process")
- Rules: CR 608.2c (instructions in order), the cards' own loop text; rulings below.
- Engine now: `Effect::Repeat { times: Value, effect }` (ability.rs:2661-2664) repeats a number of times
  fixed before the first iteration (resolve.rs:152-157); "Repeat this process once" has a follow-up
  pattern (oracle/patterns/repeat_process.rs). Nothing repeats while a condition holds, until a player
  stops, or "any number of times" with a choice each time. 40 unsupported lines contain "repeat this
  process".
- Cards (UNS): Ad Nauseam, Primal Surge, Grindstone, Sphinx's Tutelage, Tainted Pact, Cultivator Colossus, Eureka, Hypergenesis, Countryside Crusher, Hoarder's Greed,
  Insatiable Frugivore, Tyrant of Discord, Grist, the Hunger Tide (+1), Kindle the Carnage, Trade Secrets,
  Helm of Obedience ("repeats this process until ...").
- Rulings: Primal Surge "Repeating the process includes the instruction to repeat the process", "If putting
  any of those permanent cards onto the battlefield causes abilities to trigger, those abilities will wait to
  go on the stack until Primal Surge has finished resolving"; Ad Nauseam "Each time you put the revealed card
  into your hand and lose the appropriate amount of life, you decide whether to continue", "even if your
  life total has been reduced to 0 or less".
- Approach: `Effect::RepeatWhile { body, cond: Condition, may: Option<PlayerRef>, max_iterations }`
  (condition re-evaluated after each pass, using the pass's "this way" results; a safety cap for loops the
  rules leave to the players, CR 104.4b/732).
- Size: S-M

### G22. Tokens whose power/toughness is a value ("create an X/X ... token, where X is ...")
- Rules: CR 111.3/111.4 (the effect that creates a token defines its characteristics), 107.3 (X fixed
  as the effect is applied, 608.2h).
- Engine now: `TokenSpec { power: Option<i32>, toughness: Option<i32>, .. }` (ability.rs:1645-1656) and
  `Effect::CreateToken { spec: TokenSpec, .. }` (ability.rs:2806-2812) can only describe fixed P/T;
  there is no oracle pattern or engine path for X/X tokens (no hits for "X/X" under src/oracle). 83
  unsupported lines contain "X/X".
- Cards (UNS): Gelatinous Genesis ("Create X X/X green Ooze creature tokens"), Spoils of Blood, Mystic
  Genesis, Promise of Power, Corpse Cobble, Kin-Tree Invocation, Tumbleweed Rising, Formless Genesis,
  Sylvan Offering, Nissa, Ascended Animist, Saint Elenda, Dance of the Tumbleweeds (spree), Pest
  Infestation; token copies with value exceptions (Soul Separator, S27 #67).
- Approach: let `CreateToken`/`TokenSpec` carry `Value` P/T (or a `pt: Option<(Value, Value)>` override
  evaluated once at creation into the token's copiable values), keeping `TokenSpec` usable in
  replacements (`PlusTokens`) and predefined tokens.
- Size: M (core AST change touching every `TokenSpec` construction)

## 2. gap-activation: Activated abilities: complete cost modification and activation timing permissions/restrictions

### G03. Activated-ability cost modification is incomplete
- Rules: CR 602.2b (applies 601.2b-h to abilities), 601.2f (total cost: increases, then reductions;
  target-dependent changes are known because targets are chosen first), 118.7, 118.9 (alternative costs
  exist for activated abilities too: "rather than pay the equip cost").
- Engine now: `Game::ability_total_cost` (casting.rs:1846-1920) applies modifiers in static order (a
  reduction can be applied before a later increase), ignores `ReduceColored` and `AlternativeCost`
  (`_ => {}` at casting.rs:1900), and matches only the source (`self.matches(src, f)`), never the
  ability's targets — it isn't even given the stack object, although targets are chosen before costs
  (casting.rs:2063-2069).
  There is also no "This effect can't reduce the mana in that cost to less than one mana" floor anywhere
  in the engine (no hits outside oracle/).
- Cards (UNS): Heartstone, Zirda, the Dawnwaker, Training Grounds, Biomancer's Familiar, Power Artifact
  ("cost {2} less ... can't reduce the mana in that cost to less than one mana"); Kíli the Resourceful
  ("pay {0} rather than pay the equip cost of the first equip ability you activate each turn"), Highway
  Reaver (unearth), New Perspectives (cycling); Dwarven Mauler and 3 others ("Equip abilities you activate
  that target ~ cost {N} less"), Kopala, Warden of Waves ("Abilities your opponents activate that target a
  Merfolk you control cost {2} more").
- Rulings: Training Grounds "takes the total cost to activate ... into account, not just the cost printed
  on it" (Suppression Field example: increases first), "If an activated ability ... costs no generic mana
  ... it won't increase the cost to include a mana payment of {1}"; Power Artifact "Only affects the generic
  mana part"; Zirda: same floor wording.
- Approach: give `ability_total_cost` the stack id (targets) and the 601.2f ordering used for spells
  (collect increases, then reductions), support `ReduceColored` and a `floor_one_mana` flag on
  reductions (applies only if the cost has mana; never adds mana), and add alternative activation costs
  as an announced choice (with "first ... each turn" tracking).
- Size: M

### G04. Permissions to activate abilities outside their normal timing or limits
- Rules: CR 602.5d (sorcery-timing activation), 606.3 (loyalty abilities once per turn, sorcery timing),
  302.6 / 609.4 ("as though it had haste" for {T} abilities).
- Engine now: `can_activate` (casting.rs:1698-1790) hard-codes the sorcery check
  (`act.timing == Sorcery || act.is_loyalty`, casting.rs:1729-1732) and loyalty's once-per-turn limit
  (casting.rs:1761-1767); no static or effect can relax them (`kw::activation_allowed` can only forbid). The {T}/{Q} payability check accepts only the Haste keyword
  (casting.rs:2316-2317); there is no "as though it had haste" permission (as_though.rs implements only
  spend-as-any-color and other-graveyards).
- Cards (UNS): Leonin Shikari, Forge Anew (equip at instant speed), The Wandering Emperor, Teferi,
  Temporal Archmage (emblem), Teferi, Master of Time, Jace's Machinations (loyalty at instant speed on any
  turn), Oath of Teferi, Urza, Planeswalker (loyalty twice each turn), Thousand-Year Elixir ("activate
  abilities of creatures you control as though those creatures had haste").
- Rulings: Leonin Shikari "You're still subject to any other restrictions on activating equip abilities";
  Oath of Teferi "you may activate the same ability of a planeswalker twice", "If you somehow control more
  than one Oath of Teferi, you won't be able to activate ... more than twice"; Thousand-Year Elixir "doesn't
  actually grant haste ... nor does it let you attack with them as though they had haste".
- The opposite restriction is missing too: "Activate only as an instant" on a mana ability (CR 602.5e) must
  stop it being activated while a spell is being cast or paid for (CR 605.3a would otherwise allow it);
  `ActivationTiming::Instant` is the unrestricted default (ability.rs:209-225), so there's no way to say
  it. Cards (UNS): Lion's Eye Diamond, Diamond Lion, Rhystic Cave (ruling LED: "it can only be activated at
  times when you can cast an instant. Yes, this is a bit weird").
- Approach: a `PlayerModification`/static "activation permission" (filter on ability kind/source:
  equip, loyalty of filter, all abilities of filter) with fields instant_timing / any_turn / per_turn_limit
  / ignore_summoning_sickness, consulted in `can_activate` and the {T} payability check; an
  `ActivationTiming::AsInstant` that requires priority with no payment in progress.
- Size: M

## 3. gap-cast-permissions: Casting permissions: richer play grants, choosing which permission is used, foretell faces

### G18. Play/cast grants from resolved effects are too coarse
- Rules: CR 601.3, 305.9 / 305.1 ("you may cast that card" doesn't let you play a land), 118.9 (an
  alternative cost attached to a permission), 601.3e, 702.8 (flash timing given by the permission).
- Engine now: `PlayGrant { player, object, duration, free, source, turn }` (casting.rs:53-60) is created
  by `Effect::GrantPlayPermission { who, what, duration, free }` (ability.rs:3216-3221) and always permits
  both playing a land and casting (`permission_allows_with` ignores `land` for grants, casting.rs:384-390).
  A grant can't be cast-only, can't carry an alternative cost ("pay life equal to its mana value rather than
  pay its mana cost") or an extra cost ("A spell cast this way costs {2} more"), and can't give flash timing
  ("you may cast them as though they had flash").
- Cards (UNS; 126 unsupported lines contain "you may cast that card/it/those cards", part of them for
  this reason): Ragavan, Nimble Pilferer ("exile the top card of that player's library. Until end of turn, you
  may cast that card"); Hurl Through Hell; Xander's Pact, Inside Information ("If you cast a spell this way,
  pay life equal to its mana value rather than pay its mana cost": an alternative cost on the grant); Invasion of Gobakhan ("its owner may play it. A spell cast this way costs {2}
  more"); Azula, Cunning Usurper ("cast them as though they had flash"). Patterns currently accept only
  "you may play" (or texts whose card can't be a land) because a grant worded "you may cast" would let a
  land be played (oracle-card_flow implementer note).
- Approach: extend `PlayGrant`/`GrantPlayPermission` with `spells_only`, `alt_cost: Option<Cost>`,
  `extra_cost`, `flash` (mirroring `PlayPermission`, ability.rs:2268-2280) and honour them in
  `permission_allows_with` and `cast_options`.
- Size: S-M

### G31. Choosing which permission a cast or land play uses; per-type permissions
- Rules: CR 601.2/601.3 (a player announces how a card is cast, including which permission allows casting
  it from a zone), 305.1/305.9; Muldrotha rulings.
- Engine now: kw/once_each_turn_cast.rs (header, lines 9-14): a spell cast from the graveyard "uses the
  permission of the first such object that allows it"; there is no decision for which permission is used,
  and once-each-turn usage is recorded per object (`TurnHistory::once_permissions_used: Vec<ObjectId>`,
  game.rs:446), so "a land and a permanent spell of each permanent type" can't be tracked.
- Cards (UNS): Muldrotha, the Gravetide ("During each of your turns, you may play a land and cast a
  permanent spell of each permanent type from your graveyard"); Karador + Yawgmoth's Will / Lurrus combos
  consume the wrong permission.
- Rulings: Muldrotha "If multiple effects allow you to play a card from your graveyard, you must announce
  which permission you're using as you begin to play the card", "you may cast an artifact creature spell as
  your artifact spell and cast another artifact creature spell as your creature spell", "Use the type of the
  card as it's played or cast to determine which permanent type to count it as".
- Approach: make the permission part of the cast/land-play action (a `CastOption` field listing the
  permission source and, for typed permissions, the type slot), consume exactly that one, and key usage by
  (source, slot).
- Size: M

### G21. Foretell from exile only offers the front face
- Rules: CR 702.143 (foretell), 712.11b (modal DFC cast as either face), 601.3e.
- Engine now: kw/foretell.rs:225-233 builds every foretell option with `FaceState::Front`; foretell costs
  "equal to its mana cost reduced by {2}" use the front face's cost.
- Cards: Ethereal Valkyrie / any MDFC foretold (Kolvori, God of Kinship // The Ringhart Crest example).
- Rulings: Ethereal Valkyrie "If you foretell a modal double-faced card, the foretell cost will be based on
  the mana cost of the face you cast from exile ... you can't play that card as a land".
- Approach: iterate `castable_faces` as escape/flashback already do (kw/escape.rs:54).
- Size: S

## 4. gap-trigger-timing: Trigger detection at event time; resolution-time keyword values; draw-step draw tracking

### G09. Trigger conditions are checked after the whole resolution, not immediately after each event
- Rules: CR 603.2 (an ability triggers when its trigger event occurs), 603.10 ("objects that exist
  immediately after an event are checked ... and continuous effects that exist at that time are used to
  determine ... what the objects involved in the event look like"; leaves-the-battlefield looks back),
  603.6a (enters triggers checked each time an event puts permanents onto the battlefield), 608.2c
  (later instructions of the same resolution happen after that check).
- Engine now: events are queued in `self.events` and trigger detection runs in `flush_events`
  (triggers.rs:124-161), which recomputes the *current* state first (triggers.rs:130-132). A resolving
  spell or ability flushes only at its end (stack.rs:802) or before creating a delayed trigger
  (resolve.rs:1522, 1566). So a later instruction of the same resolution changes whether earlier events
  match: an enters trigger with a power/type/controller condition sees the token after "Put two +1/+1
  counters on it"; `EnteredPermanent::as_entered` (game.rs:383-385) is likewise taken at flush time
  (reviewer note on wf_b2f642ec). The amass action works around it locally; living weapon, job select and
  For Mirrodin! needed their own "check triggers between creating and attaching" fixes.
- Cards: any "Create a token ... Put N +1/+1 counters on it"/"It gains ..." effect combined with
  conditional enters triggers (e.g. Garruk's Uprising "Whenever a creature with power 4 or greater enters",
  Elemental Bond, Guardian Project), "The token enters with N counters" built as create-then-put (reviewer
  note wf_a01a7158: anything checking the token's P/T as it enters sees a 0/0).
- Approach: snapshot what triggers need at event time — evaluate `detect_triggers` per event right after
  each primitive action (or record each event with the characteristics of the objects involved, as
  `as_entered` does, at emission rather than flush), keeping batch boundaries for "one or more" triggers.
  Then remove the local workarounds.
- Size: L

### G13. Keyword parameters that vary ("bushido X") are frozen when the trigger triggers
- Rules: CR 107.3c/608.2h (X defined by text is evaluated as the ability resolves), Fumiko ruling.
- Engine now: keyword-derived triggered abilities embed the keyword's current `n` as a constant
  (kw/bushido.rs: `Value::c(n)` in `derived`), and `AddKeywordX` (layers.rs:1060, 1630) evaluates X when
  characteristics are computed, so the bonus is fixed at trigger time.
- Cards: Fumiko the Lowblood (supported; wrong amount if attackers change before resolution).
- Rulings (UNCOVERED): Fumiko "The bushido bonus is calculated each time Fumiko's bushido trigger
  resolves, based on the number of attackers at that time."
- Approach: when a keyword's N comes from `AddKeywordX`, give the derived ability a `Value` that
  re-reads the keyword's value from the source on resolution (or carry the `Value` in `Keyword`).
- Size: S

### G30. "Except the first one they draw in each of their draw steps"
- Rules: CR 504.1 (draw step draw), 121.2; the cards' wording counts draws made during that player's draw
  step.
- Engine now: `Event::Drew { player, card, nth }` (events.rs:121-126) counts draws per turn; nothing records
  which draws happened in the player's current draw step, and the draw replacement events
  (`ReplacementEvent::Draw`, ability.rs:1730) can't be qualified by it.
- Cards (UNS, 10): Orcish Bowmasters, Notion Thief, Hullbreacher, Alhammarret's Archive, Teferi's Ageless
  Insight, Chains of Mephistopheles, Magus of the Chains, Xyris, the Writhing Storm, Leela, Sevateem
  Warrior, Bard, King of Dale.
- Rulings: Notion Thief "If two or more players each control a Notion Thief and a player would draw a card
  other than the first one in their draw step, that player chooses one of the applicable Notion Thief effects
  to apply"; "If an opponent is instructed to draw a card then discard a card, and Notion Thief causes you to
  draw a card instead, that opponent still discards a card".
- Approach: track draws per (player, step) in `TurnHistory`, expose a filter/condition "not the first card
  drawn in their draw step" usable by draw triggers and draw replacements.
- Size: S

## 5. gap-targeting: Target and choice constraints across several objects; exact target counts

### G06. Target constraints across several targets (group requirements)
- Rules: CR 115.1, 115.3, 601.2c (targets chosen with all their requirements), 700.2 (modes), 115.10
  ("each mode must target a different player").
- Engine now: `TargetSpec` (ability.rs:584-601) has only `what`, `min`, `max`, `distinct_from`, `divide`,
  `chosen_by_opponent`, `condition`. Nothing can require targets to be in the same zone/graveyard, to have
  different or the same controllers, to share a creature/card type, to have equal toughness, to have a total
  mana value/power at most N, or to be one per opponent ("for each opponent, up to one target creature that
  player controls"). No code in the engine checks such relations (no hits for "single graveyard",
  "different controller", "same controller" outside oracle/).
- Cards (UNS): Decompose, Arashin Sunshield, Famished Ghoul, Unlicensed Hearse, Pestilent Cauldron, Martyr
  of Bones ("from a single graveyard"); Return from Extinction, Unbury, Raise the Draugr, Secret Tunnel
  ("that share a creature type"); The Trickster-God's Heist ("share a card type"); Simic Guildmage ("another
  target creature with the same controller"); Cloud, Midgar Mercenary/Limit Break ("with different
  controllers"); V.A.T.S. ("with equal toughness"); The Super Hero Civil War, Tocasia, Dig Site Mentor and
  Joshua's chapter III ("total mana value N or less"); Mass Mutiny, Molten Primordial, Hideous Taskmaster,
  In the Darkness Bind Them, Bronzebeak Foragers, Diluvian Primordial, Sheoldred // The True Scriptures,
  Age of Ultron, Battle at the Helvault, Vault 13, The Parting of the Ways ("for each opponent/player, ...
  up to one target ... that player controls"); Vindictive Lich, Balor, Shadrix Silverquill, Splinter & Leo
  ("Each mode must target a different player").
- The same relations are missing for untargeted choices of several cards (searches, "choose", costs):
  "with different names" (Saheeli Rai -X, Transmutation Font, Ormos, Archive Keeper, Battle for Bretagard),
  "for each card type, ... a card of that type" (Atraxa, Grand Unifier), "total mana value X or less" (Rod of
  Absorption); `library::search` and `ask_objects` validate only count and filter per card
  (library.rs:106-135).
- Rulings (UNCOVERED): Return from Extinction / Unbury / Raise the Draugr "the cards must share at least one
  creature type"; Vindictive Lich "You can't choose more modes ... than you have opponents".
- Approach: add a `group: Vec<TargetGroupRule>` to the ability's targeting (SameZone, SameController,
  DifferentControllers, ShareCreatureType, ShareCardType, EqualToughness, TotalAtMost(Value,
  stat), OnePerPlayer(PlayerFilter)) checked in target_rules.rs when choosing (601.2c) and, where the rules
  say so, on resolution (608.2b only checks each target individually, so most are choice-time only); a
  per-player slot expansion for "for each opponent ... target"; a cross-mode "different player" rule.
- Size: L

### G07. Exact target counts that depend on choices (multikicker, "X target creatures")
- Rules: CR 601.2c, 702.33d (multikicker), 115.1 ("X target creatures" means exactly X).
- Engine now: `TargetSpec.min` is a fixed `u32` (ability.rs:586) while `max` is a `Value`; "X target
  creatures"/"one more than the number of times it was kicked" compile as min 1 (or 0), max X, so fewer
  targets may be chosen and more kicks than targets are allowed.
- Cards: Comet Storm, Strength of the Tajuru (supported, but approximate), Thrive, Rot-Curse Rakshasa
  ("each of X target creatures").
- Rulings (UNCOVERED): Comet Storm / Strength of the Tajuru "The number of targets you choose for ... is one
  more than the number of times it's kicked".
- Approach: make `min` a `Value` (about 36 constructions; `TargetSpec::one/up_to` helpers keep most call
  sites unchanged) and evaluate both bounds after X/kicks are announced (601.2b before 601.2c).
- Size: S-M

## 6. gap-event-causes: Event attribution: who put counters (and whether as a cost), what destroyed or countered something

### G08. Who put counters, and counters put as a cost vs. by an effect
- Rules: CR 122.6, 122.6a (the player who puts counters: the controller of the spell/ability, or the player
  the effect names, e.g. tribute's opponent); 118.3 / 602.2 (counters put as a cost aren't put by an
  effect: Doubling Season "loyalty ... put on as a cost, not as an effect").
- Engine now: `Event::CountersAdded { target, kind, n }` (events.rs:140-144) records no player and no
  source; `TriggerCond::CountersPut { filter, kind }` (ability.rs:2404) can't say "you put";
  `TurnHistory::counters_put` is a bare count (game.rs:431). `counter_rules::who_puts_counters`
  (counter_rules.rs:314-320) infers the putter from the source's controller, which is wrong for tribute
  (the chosen opponent puts them, kw/tribute.rs) and has no notion of a cost. Loyalty and "put a counter
  on ~" costs go through the same `add_counters` as effects (casting.rs:2595-2598, 2761-2764), so an
  "If an effect would put one or more counters" replacement can't exclude costs.
- Cards (UNS): All Will Be One, Stocking the Pantry and other "Whenever you put one or more counters on"
  triggers; Doubling Season and Selesnya Loft Gardens ("If an effect would put one or more counters ...";
  Doubling Season's counter half is UNS) need the cost/effect split, while "If you would put" replacements
  (Vorinclex, Monstrous Raider: supported) correctly apply to costs too.
- Rulings: tribute (11 cards, e.g. Nessian Wilds Ravager) "For effects that check which player put counters
  on the entering creature, the player chosen to pay tribute puts those counters on it" (UNCOVERED); Doubling
  Season "if you activate an ability whose cost has you put loyalty counters on a planeswalker, the number you
  put on isn't doubled"; All Will Be One "toxic ... those counters are placed as a single event, and the
  ability triggers one time".
- Approach: add `by: Option<PlayerId>` and `as_cost: bool` to `ReplEvent::AddCounters`/`Event::CountersAdded`
  (and to enters-with-counters), set by every caller (costs pass `as_cost`, tribute passes the opponent);
  add a `by: PlayerRel` to `TriggerCond::CountersPut` and `ReplacementEvent::PutCounters`; an
  `effect_only` flag for "If an effect would put".
- Size: M

### G16. Events don't record what caused a destruction or a counter
- Rules: CR 701.8 (destroy), 701.6 (counter); trigger and condition wording "destroyed/countered by a
  spell or ability an opponent controlled" (Cobra Trap ruling: "A spell or ability destroys a permanent
  only if that spell or ability specifically contains the word 'destroy'"), umbra armor (702.89a: the
  spell or ability that tried to destroy the creature is what destroys the Aura).
- Engine now: `Event::Destroyed { obj }` (events.rs:244-246) and `Event::Countered { what }`
  (events.rs:89-91) carry no cause; `ReplEvent::Destroy` has a `source` (replacement.rs:129-132) but it's
  dropped from the event. `ZoneChange.by` is a player only. Umbra armor's replacement runs
  `Effect::Destroy { what: Sel::This }` in the Aura's own context (kw/umbra_armor.rs:34-42), so the Aura is
  destroyed by itself rather than by the original spell or ability.
- Cards (UNS): Karmic Justice ("Whenever a spell or ability an opponent controls destroys a noncreature
  permanent you control"), Cobra Trap, Summoning Trap (history conditions on that cause).
- Rulings: Karmic Justice "Spells and abilities that cause you to sacrifice permanents will not cause
  Karmic Justice's ability to trigger"; Cobra Trap "destroys a permanent only if that spell or ability
  specifically contains the word 'destroy'"; Hyena Umbra "that spell or ability is what causes the Aura to
  be destroyed instead ... if a spell or ability deals lethal damage ..., the game rules regarding lethal
  damage cause the Aura to be destroyed".
- Approach: add `cause: Option<ObjectId>` (the resolving spell/ability, None for SBAs) to `Destroyed` and
  `Countered`, record it in `TurnHistory`, add trigger/condition forms keyed on its controller, and make
  `ReplacementAction::Instead` effects inherit the replaced event's cause.
- Size: S-M

## 7. gap-spell-costs: Spell costs from other objects: external alternative costs, optional additional costs, minimum costs, any-graveyard costs

### G01. Alternative costs offered by other objects ("rather than pay the mana cost for spells you cast")
- Rules: CR 118.9, 118.9a (only one alternative cost), 601.2b, 601.2f; jump-start (702.133) is not an
  alternative cost, so it combines with one (Radical Idea ruling).
- Engine now: `Game::cast_options` (crates/mtg-engine/src/casting.rs:610-637) builds alternative-cost
  options only from the card's own `CostTarget::ThisSpell` statics (plus Omniscience-style "free from hand",
  casting.rs:638-650). `CostModifier { applies_to: CostTarget::Spells(_), change: AlternativeCost(_) }` from
  other permanents is explicitly ignored when totalling costs (casting.rs:1634-1637) and never produces a
  cast option. A cast action is identified by card + `CastMethod`, so "jump-start/permission X *and* an
  external alternative cost" can't be expressed.
- Cards (UNS): Fist of Suns, Jodah, Archmage Eternal, Rooftop Storm, Runeforge Champion, Darksteel
  Monolith, As Foretold, Grenzo, Crooked Jailer, Charred Foyer, Tlincalli Hunter, Demon of Fate's Design,
  Cramped Vents ("once each turn/once during each of your turns" variants need per-source use tracking,
  cf. `TurnHistory::once_permissions_used`, game.rs:446). (Alternative costs attached to a resolved
  effect's permission are G18; static `PlayPermission`s already carry a `cost`, ability.rs:2278-2279.)
- Rulings to cite once fixed: Radical Idea "you may pay that alternative cost when you jump-start a spell";
  Fist of Suns "You can't combine this with other alternative costs, such as flashback", "the only legal
  choice for X is 0".
- Approach: in `cast_options`, also scan `self.statics.cost_modifiers` for `Spells(f)` +
  `AlternativeCost` matching the would-be spell (reuse `spells_change_applies_as`), producing an option
  per (face, method) that has no alternative cost yet (normal cast, jump-start, permission casts, not
  flashback/escape/other alt costs). Add an optional "once each turn" use key.
- Size: M

### G02. Optional/choice additional costs and flash-for-cost granted to classes of spells by other objects
- Rules: CR 601.2b, 601.2f, 118.8; 601.3c.
- Engine now: from other permanents' statics only `AdditionalCost`, increases and reductions apply;
  `OptionalAdditionalCost`, `AdditionalCostChoice` and `FlashForAdditionalCost` with
  `CostTarget::Spells(_)` are dropped (casting.rs:1634-1637); `cost_choices.rs` only reads the spell's own.
- Cards (UNS): Defiler of Vigor/Faith/Dreams/Flesh/Instinct ("As an additional cost to cast green permanent
  spells, you may pay 2 life. Those spells cost {G} less ... if you paid life this way"), Chorus of the
  Conclave ("you may pay any amount of mana").
- Rulings: Defiler of Vigor "You may only pay the additional cost once per permanent spell."; "this ability
  does not cause the spells to have Phyrexian mana symbols".
- Also missing: a minimum total cost applied after all increases and reductions ("each spell that would
  cost less than three mana to cast costs three mana", Trinisphere, UNS; `CostChange` has no such kind,
  ability.rs:2092-2119). Ruling: Trinisphere "start with the mana cost or alternative cost you're paying,
  add any cost increases, then apply any cost reductions. Finally, apply Trinisphere's effect".
- Approach: collect optional additional costs from matching `Spells(f)` modifiers in `cost_choices.rs`
  (announced at 601.2b, recorded under a per-source name in `CastInfo::paid`); allow a cost modifier to
  be conditional on that name; add `CostChange::MinimumMana(n)` applied last.
- Size: S-M

### G20. Cost parts that look only at your own zones
- Rules: CR 118 / 602.2b: "Exile a Fungus card from a graveyard" may use any graveyard.
- Engine now: `cost_zone_cards` (casting.rs:2494-2508) returns only `p`'s graveyard/hand/library for
  `CostPart::Exile { zone, .. }`; "from a single graveyard" needs G06's group rule.
- Cards: Thelon of Havenwood ("{B}{G}, Exile a Fungus card from a graveyard": compiles, but can only use
  your own graveyard), Night Soil (UNS: "Exile two creature cards from a single graveyard").
- Approach: carry an owner qualifier on `CostPart::Exile` (yours / any / single graveyard) and choose
  across all graveyards.
- Size: S

## 8. gap-zone-moves: Zone changes: Auras attached to cards in graveyards, full 'instead' destinations, fabricate fallback

### G28. Auras attached to (or targeting) cards outside the battlefield
- Rules: CR 303.4a (an Aura spell's target is defined by its enchant ability, e.g. "Enchant creature card in
  a graveyard"), 303.4b-c, 702.5a, 704.5m; 607.2c / 607.1 ("enchant creature put onto the battlefield with
  ~").
- Engine now: `aura_target_spec` (attach.rs:74-84) lets the Aura spell target a card in a graveyard, but
  `legal_attachment_as` (attach.rs:107-140) returns false for any object not on the battlefield
  (attach.rs:138), so such an Aura can't enter attached and would be put into the graveyard by 704.5m
  before its enters trigger resolves. There's also no "loses enchant A and gains enchant B" handling of
  the enchant keyword's filter beyond generic keyword add/remove, nor a linked "put onto the battlefield
  with ~" enchant quality.
- Cards (UNS): Animate Dead, Dance of the Dead, Necromancy ("becomes an Aura with 'enchant creature put onto
  the battlefield with ~'"), Spellweaver Volute ("Enchant instant card in a graveyard").
- Rulings: Animate Dead "You target a creature card in a graveyard when you cast it. It enters the battlefield
  attached to that card. Then it returns that card to the battlefield, and attaches itself to the card
  again", "If the creature put onto the battlefield has protection from black ... Animate Dead won't be able
  to attach to it. It will be put into the graveyard as a state-based action", "A creature card with shroud
  may be targeted by Animate Dead".
- Approach: allow attachment to objects in the zone the enchant filter names (graveyard), keep
  `attached_to` across that zone, have 704.5m use the enchant filter's zone; support swapping the enchant
  keyword in layer 6 and a linked enchant quality (607.2c).
- Size: M

### G23. "Instead" zone-change replacements drop all destination details
- Rules: CR 614.1a, 614.6 (the modified event happens instead), 701.6 (counter destinations: Hinder,
  Desertion, Delay), 702.62 (suspend granted in exile), 111/708 (face down), 110.2 (under whose control).
- Engine now: `ReplacementAction::MoveInstead(dest)` (replacement.rs:1158-1181) keeps only `dest.zone`
  and `dest.position`; `Destination`'s `tapped`, `controller`, `face_down`, `with_counters`, `attacking`,
  `transformed`, `with_mods`, `attached_to` (ability.rs:504-529) are ignored, and a choice between two
  positions ("top or bottom") can't be expressed.
- Cards (UNS): Delay, Gandalf of the Secret Fire ("exile it with three time counters ... If it doesn't have
  suspend, it gains suspend"; S29 #37: about 12-17 cards share the phrase), Hinder ("your choice of the top
  or bottom"), Desertion ("onto the battlefield under your control").
- Rulings: Delay "If the target spell was cast with flashback, Delay's effect will exile it, not the
  flashback effect. The card will get time counters and gain suspend"; Desertion "The card is put onto the
  battlefield ... not ... cast from your hand"; Hinder "Hinder's controller, not necessarily the controller
  of the countered spell, chooses where the countered spell goes".
- Approach: build the replacement `MoveEv` from the whole `Destination` (as `move_to_destination` does,
  resolve.rs:2195-2240: EtbInfo tapped/controller/counters/face_down/attacking), add a
  `Destination::choice` of positions asked of the replacement's controller, and a "gains suspend" effect for
  the exiled card (a keyword grant that follows the card in exile, CR 400.7 exception like 400.7g).
- Size: M

### G24. Fabricate ignores counters being prevented
- Rules: CR 702.123a + Angel of Invention ruling ("If you can't put +1/+1 counters on the creature for any
  reason as fabricate resolves ..., you just create Servo tokens").
- Engine now: kw/fabricate.rs `derived` (lines 41-70) asks "may put counters" whenever the source is on the
  battlefield and creates Servos only if the player declined (`Not(PrevHappened)`); if a replacement
  effect prevents the counters ("can't have counters put on it", Solemnity), the player gets neither.
- Approach: decide "can't put" by asking the replacement pipeline whether an `AddCounters` event would be
  prevented (as kw/riot.rs `counters_prevented` already does), and treat "put 0" as not putting.
- Size: S

## 9. gap-simultaneity: Simultaneous multi-player and multi-object actions; shuffling empty sets

### G10. "Each player ..." effects run one player at a time instead of choices-then-simultaneous
- Rules: CR 101.4 (choices in APNAP order, then actions simultaneously), 608.2e, 608.2f.
- Engine now: `Effect::ForEachPlayer` (resolve.rs:135-143) executes the whole body for one player before the
  next, so player 2 chooses after player 1's action has already happened, the events of each player land in
  different batches, and a card put onto the battlefield by one player can be copied by another's Clone.
  Only `Effect::Sacrifice` and `Effect::Discard` with plural players use `apnap_round` (resolve.rs:237-260,
  1121-1140) and act simultaneously.
- Cards: Show and Tell, Tempting Wurm, Hunted Wumpus, Kynaios and Tiro ("Each player may put ... from their
  hand onto the battlefield", UNS for this reason); Exhume (supported, moves cards one player at a time,
  r110 pattern); tempting offers (Tempt with Discovery etc.: accepted opponents' effects happen one by one,
  so "one or more" triggers fire per player and Iwamori-style choices see earlier results); "each player
  shuffles ... then draws that many" (done per player).
- Rulings: Show and Tell "After all choices are made, the cards are put onto the battlefield simultaneously"
  and "those choices are made after all players choose their card" (UNCOVERED); tempting offer "the effect
  happens simultaneously for each one who accepted the offer" (cited, but only the order is tested).
- Approach: a two-phase executor for ForEachPlayer bodies whose actions are simultaneous-capable (moves,
  token creation, draws, life changes): collect each player's choices in APNAP order (`apnap_round`), then
  perform one combined action (one `move_objects` call / one event batch). Keep per-player sequencing for
  bodies that the rules process separately (608.2f).
- Size: M-L
- Residual (found in the review of rulings-P149, Nov 19; the two-phase executor, `simultaneous.rs`, now does
  the above for moves, sacrifices, discards, searches, damage, life, tokens and control changes): a dig's
  "take" step is performed for each player in turn, its reveal and its move together. Explore the Vastlands
  ("Each player looks at the top five cards of their library and may reveal a land card and/or an instant or
  sorcery card from among them. Each player puts the cards they revealed this way into their hand and the
  rest on the bottom of their library in a random order.") compiles the reveal and the "puts ... into their
  hand" of the next sentence into one `DigStep::Take`, which the executor can't plan, so a scratch test
  found the active player's two revealed cards already in their hand when the next player chose (CR 101.4:
  all reveal, in turn order, then the cards are put into hands together). Its ruling (the order of the
  reveals, each player knowing the earlier ones) holds and is cited
  (`tests/rulings/r_p149_payments.rs`, `explore_the_vastlands_players_choose_in_turn_order_seeing_earlier_reveals`).
  No observable difference was found: the instruction's events are one batch either way, and the revealed
  cards are known to the later players anyway. Fix: plan `DigStep::Take` in `simultaneous.rs` (choose and
  reveal for each player in turn, then move the chosen cards together, as `Plan::Search` does), or compile
  the reveal as its own step that leaves the cards in place (`dig_grammar.rs`). Size S-M.

### G25. "Shuffle ... into their library" doesn't shuffle when there's nothing to shuffle in
- Rules: CR 701.24c, 701.24d (the library is shuffled even if the set of objects is empty or they aren't
  where they're expected), 701.24e/f (shuffle triggers).
- Engine now: `Effect::ShuffleInto` (resolve.rs:1346-1367) shuffles only the libraries of owners of the
  objects actually moved; with an empty hand and graveyard nothing is shuffled. `ShuffleIntoLibrary`
  (resolve.rs:1368-) already follows 701.24c/d. The Timetwister family compiles to `ShuffleInto`
  (oracle/patterns/r400_zones.rs:143).
- Cards: Timetwister, Time Reversal, Echo of Eons, Commit-style "shuffle your hand and graveyard".
- Approach: give `ShuffleInto` the player(s) whose library is shuffled (or compile these to
  `ShuffleIntoLibrary`) and always shuffle.
- Size: S

## 10. gap-mana-payment: Mana and payment: X limits and colours, alternative ways to pay symbols, spend triggers for abilities, player mana abilities

### G05. Paying costs: X restrictions and alternative ways to pay mana symbols
- Rules: CR 107.3a/107.3f (X chosen as announced, within what the text allows: "X can't be 0"); 107.3a and
  601.2b with an alternative cost whose X is defined by what is exiled (Shoals); 609.4b / 118 payment
  modifications ("Spend only black mana on X"; K'rrik: "For each {B} in a cost, you may pay 2 life rather
  than pay that mana" changes only how the cost is paid).
- Engine now: `Decision::ChooseX { source, max }` (decision.rs:73) has no minimum; every caller
  (casting.rs:1341, 1992; mana_abilities.rs:594; kw/suspend.rs:203; kw/morph_face_up.rs:151) accepts any
  n >= 0. `SpendContext` (mana.rs:423-443) has no way to say which mana may pay the X part. The only
  pay-life-for-mana mechanism is Phyrexian symbols (cost_rules.rs); there's no player modification that
  makes {B} payable with life. The alternative-cost compiler refuses X (costs_casting_alt.rs plain_cost),
  and the casting flow has no "X defined by the cost paid" path.
- Cards (UNS): Hogaak, Arisen Necropolis ("You can't spend mana to cast ~": only convoke/delve may pay);
  Thieving Skydiver, Expansive Reapplication, Marath, Will of the Wild ("X can't be 0");
  Consume Spirit, Drain Life, Soul Burn, Crypt Rats ("Spend only black mana on X"); K'rrik, Son of Yawgmoth;
  Disrupting Shoal, Nourishing Shoal and the other Shoals ("exile a blue card with mana value X from your
  hand rather than pay this spell's mana cost").
- Rulings (UNCOVERED): Disrupting Shoal "include the value chosen for that X when determining the mana value
  of that spell, even if it was cast for an alternative cost and no mana was spent on X"; K'rrik "doesn't
  modify or reduce costs you pay. It changes only how you may pay those costs", "You can't pay 2 life to pay
  for generic mana"; familiars/Helm of Awakening "the generic X cost is still considered generic" (S27 #45/#73).
- Approach: add `min` to `ChooseX` (and validate); add a per-payment restriction "X paid only with mana of
  color C" in `SpendContext` honoured by the solver; a player modification "may pay N life for each {C}
  symbol" handled where Phyrexian symbols are announced (`cost_rules::announce_phyrexian`); an alternative
  cost part "exile a card with MV X" that fixes X from the exiled card.
- Size: M

### G19. Mana: spend triggers for abilities, symbol-type restrictions, player mana abilities
- Rules: CR 106.6 (spending restrictions), 106.6a (mana that triggers when spent), 605.1a/605.3 (a player
  may be granted "any time you could activate a mana ability, you may pay 1 life: add {C}"), 107.4/118.
- Engine now: `Effect::AddManaWithSpentTrigger { add, spell_filter, body }` (ability.rs:3025-3029) only
  fires for spells; `ManaRestriction` (mana.rs) has no "can't be spent to pay generic mana" or "only on
  X" kinds; there's no player-level mana ability usable during payment (mana_abilities.rs only activates
  abilities of objects).
- Cards (UNS): Sunken Palace ("When you spend this mana to cast a spell or activate an ability, copy that
  spell or ability"), Jegantha, the Wellspring and The Rebellious Intelligence ("This mana can't be spent to
  pay generic mana costs"; ruling "You can spend mana from Jegantha's mana ability to pay for a hybrid
  symbol such as {2/W}, but only if you choose to pay the colored mana component"), Channel ("Until end of
  turn, any time you could activate a mana ability, you may pay 1 life. If you do, add {C}"; ruling "Once
  your life total is 0, you can't pay any more life").
- Approach: generalise the spent trigger to `SpendContext.is_ability`; add `ManaRestriction::NotGeneric`
  and an X-only/colour-for-X restriction (see G05) in the solver's per-symbol matching; a
  `PlayerModification::ManaAbility(Cost, ManaProduction)` offered by the payment solver like an
  object's mana ability.
- Size: M

## 11. gap-ability-grants: Layer 6 and linked abilities: gaining others' abilities, partial keyword loss, ability-quality hexproof, linked targets

### G11. Gaining the activated (and triggered) abilities of other objects
- Rules: CR 613.1f (layer 6 ability-adding effects), 613.8 (dependency: what the effect copies depends on
  other layer-6 effects), 607.5 (linked pairs gained together), 201.5b (a gained ability that names its
  original object uses the new object's name; Necrotic Ooze ruling).
- Engine now: `Modification` (ability.rs ~1520-1560) has `AddAbility(Ability)`, `AddKeyword`,
  `AddKeywordsOf { kinds, from }` (keywords only) and `AddThisAbility`, but nothing that copies the
  activated/triggered abilities of the objects a filter/selection names, re-evaluated continuously.
- Cards (UNS): Necrotic Ooze, Experiment Kraj, Quicksilver Elemental ("gains all activated abilities of
  target creature until end of turn"), Agatha's Soul Cauldron, Koh, the Face Stealer (activated and
  triggered), Steward of the Harvest, Manascape Refractor, Skill Borrower, Myr Welder, Idris, Soul of the
  TARDIS.
- Rulings: Necrotic Ooze "gains only activated abilities. It doesn't gain keyword abilities (unless those
  keyword abilities are activated)", "references the card it's printed on by name ... as though it
  referenced Necrotic Ooze"; Experiment Kraj "costs of the activated abilities ... must be paid with the
  correct colors"; S27 #63/#66 colon rulings (Steward of the Harvest/Skill Borrower, Koh/Idris).
- Approach: `Modification::AddAbilitiesOf { from: Sel|Filter, kinds: {Activated, Triggered}, zone }` in
  layer 6, computed after the source objects' own layer-6 state (dependency per 613.8 since the copied set
  depends on other layer-6 effects), with `~` in the copied text rebound to the gaining object and
  link ids preserved (607.5).
- Size: M

### G12. Losing or targeting by part of a keyword: one protection/landwalk instance; "hexproof from" abilities
- Rules: CR 702.14 (landwalk variants are separate abilities), 702.16 (each "protection from X" is a
  separate ability; losing "protection from red" leaves others), 613.1f; 702.11d ("hexproof from
  [quality]" where the quality can describe the spell or ability itself).
- Engine now: `Modification::RemoveKeyword(KeywordKind)` (ability.rs:1551) removes every instance of a
  kind; there's no way to remove "protection from red" or "islandwalk" only. Hexproof-from qualities are
  matched only against the ability's *source* (`object_untargetable`, stack.rs:457-475), so "hexproof from
  activated and triggered abilities" can't be expressed.
- Cards (UNS): Mystic Decree ("All creatures lose flying and islandwalk"), Shelkin Brownie ("loses all
  'bands with other' abilities", which must not remove plain banding), Volatile Stormdrake ("hexproof
  from activated and triggered abilities"; ruling "can't be the target of any activated or triggered abilities your opponents control").
- Approach: `RemoveKeyword` with an optional parameter/filter match (`RemoveKeywordInstance(Keyword)`);
  let hexproof/protection quality filters also be matched against the targeting stack object (kind:
  spell/activated/triggered).
- Size: S

### G15. Linked abilities that refer to the player or object a previous ability affected (CR 607.1)
- Rules: CR 607.1 (one ability affects objects or *players*, the other refers to them), 607.1d (linked
  across a created token), 607.3.
- Engine now: linked data exists for exiled cards (`GameObject::linked`, `Sel::Linked`, eval.rs:907) and
  for choices (`linked_choices` with a `player` field, eval.rs:197-210, 707-710), but no effect records
  *the target* of one ability for its linked partner, and `Effect::Choose` only records choices made with
  a `ChoiceKind`.
- Cards (UNS): Laquatus's Champion, Soul Scourge ("When ~ leaves the battlefield, that player gains 6
  life"), Ugin, the Ineffable ("When that token leaves the battlefield, put the exiled card into your
  hand", linked across the token, 607.1d).
- Rulings: Laquatus's Champion "the player who gains 6 life is the player who was the target of the first
  ability (or, if that ability is still on the stack, the player who is its target)".
- Approach: an `Effect::NoteLinked { what: Sel }` (or a flag on targets) that stores entities in the
  source's linked data under the ability's link id, plus `Sel::LinkedPlayer`; for a still-pending
  first ability, read the target from the stack object (the ruling's parenthetical).
- Size: S-M

## 12. gap-rule-statics: Missing rule-modifying statics (can't be copied, counters persist, damage not removed, sacrifice/payment restrictions, face-up restrictions, turns taken, as-though infect)

### G14. Rule-modifying statics the engine has no representation for
- Rules / engine now (none of these exist anywhere outside oracle/, checked by grep):
  - "[This] can't be copied" (CR 113.6g, 707.10): `copy::copy_spell` (copy.rs) never checks it.
    Cards (UNS): See Double, Display of Power, Choreographed Sparks, Gogo, Master of Mimicry, Ulalek.
  - "Counters remain on ~ as it moves to any zone other than a player's hand or library" (exception to
    CR 122.2 / 400.7): Skullbriar, the Walking Grave, Me, the Immortal. Rulings: Skullbriar "The counters
    that remain ... aren't 'placed'", "Counters that adjust power and/or toughness affect Skullbriar's power
    and/or toughness in zones other than the battlefield".
  - "Damage isn't removed from ~ during cleanup steps" (modifies CR 514.2): Ancient Adamantoise, Uthgardt
    Fury, Switchgrass Grazer, Patient Zero, Victory of the Pyrohammer, Case of the Market Melee. Ruling:
    Ancient Adamantoise "Effects that remove all damage from a permanent (such as regeneration) will still
    remove damage".
  - "Spells and abilities your opponents control can't cause you to sacrifice permanents" (CR 701.21):
    `Restriction::CantBeSacrificed(Filter)` (ability.rs:2019, actions.rs:1168) has no notion of what
    causes the sacrifice. Cards: Sigarda, Host of Herons, Tajuru Preserver, The Master, Multiplied. Rulings:
    Sigarda "if it would force you to sacrifice a permanent, you just don't", "It won't stop ... the legend
    rule", "you can't choose to sacrifice a permanent" for "unless you sacrifice".
  - "can't be turned face up" restrictions (CR 708, 702.37e): only merged permanents are checked
    (merge.rs:217, facedown.rs:271). Cards: Unable to Scream, Karlov Watchdog (ruling: "opponents can't
    attempt to turn face-down creatures face up either by paying a disguise or morph cost or by paying the
    mana cost of a cloaked or manifested creature").
  - Turns a player has taken ("your first, second, or third turns of the game"): `Player` has no turn
    counter (only `turn.number`, game-wide). Cards: Serra Avenger, Jace Reawakened, Spider-Man 2099, The
    Keeper of the Yellow Hat, Captivating Crossroads. Rulings: Serra Avenger "cares about how many turns
    you have taken, not ... how many turns the game has had", "If the game is restarted ... you can't cast".
  - "Players can't pay life [or sacrifice X] to cast spells or activate abilities [that aren't mana
    abilities]" (CR 118.3, 119.4): `can_pay_life` (actions.rs:1386-1388) only checks "can't lose life".
    Cards (UNS): Karn's Sylex, Yasharn, Implacable Earth, Angel of Jubilation.
  - "All damage is dealt to you as though its source had infect" (CR 702.90, 120.3b): only the wither
    variant exists (kw/wither.rs:16); damage to players checks the source's own infect (actions.rs:1547-1556).
    Card (UNS): Phyrexian Unlife.
- Approach: one small hook each — a `Restriction::CantBeCopied(Filter)` checked in `copy_spell` and token
  copy creation; a zone-change hook keeping counters (counters not "put"); a cleanup-step check in
  turn.rs; a `cause_controller` on sacrifice (pass the resolving object's controller to
  `Game::sacrifice`); `Restriction::CantTurnFaceUp(Filter, PlayerRel)` checked by facedown/morph/disguise
  turn-up paths; `Player::turns_taken` incremented in turn begin and a `Value`; a cost-payment restriction checked in
  `can_pay_cost`/`pay_cost_part` for life and sacrifices; an "as though infect" player modification.
- Size: M (eight S pieces)

## 13. gap-combat: Combat: who declares attackers, as-though-haste attacks and tapped blockers, per-creature attack targets, trample assignment order

### G17. Combat declarations and as-though permissions
- Rules: CR 508.1 (active player declares attackers), 509.1; effects that make another player choose
  attackers (Master Warcraft); 508.4 (each creature put onto the battlefield attacking: its controller
  chooses what it attacks); 302.6 / 508.1c ("can attack as though it had haste"); 509.1a ("can block as
  though untapped"); 702.19b (lethal damage counts damage from *other creatures being assigned in the same
  step*, in whatever order the player assigns).
- Engine now:
  - `declare_attackers_step` always asks the active player (combat.rs:964-990); only blocks have a chooser
    override (`block_choice::block_decider`, combat.rs:1616-1618). Master Warcraft (UNS) needs "you choose
    which creatures attack", the active player then choosing what each attacks (ruling).
  - Attack legality checks `summoning_sick && !Haste` only (combat.rs:267); blockers must be untapped
    (`can_block_at_all`, combat.rs:337-345).
    No "as though it had haste" for attacking (Instill Energy, Frenzied Saddlebrute: UNS) or "tapped
    creatures can block as though untapped" (Masako the Humorless: UNS; ruling "allows tapped creatures to
    block only if they could otherwise block").
  - `move_to_destination` picks one attack target for all moved objects, chosen by the effect's controller
    (resolve.rs:2212-2216 -> `attack_target_for_new_attacker`, resolve.rs:2302-2306), not per object by
    each object's controller (tokens are per token, resolve.rs:2275-2296). No current card moves several
    nontoken cards attacking at once, but owner-control returns are affected.
  - Trample: attackers' assignments are made in declaration order and each sees only earlier ones
    (`combat_damage_step`, combat.rs:1818-1825; `kw::trample::lethal_damage` uses `pending`), so a
    trampler declared before another attacker blocked by the same creature can't count that damage.
- Rulings: Master Warcraft "the person who cast Master Warcraft first chooses the complete group of
  creatures that are going to attack. Then, for each of those creatures, the active player chooses who or
  what it's going to attack"; "You choose attackers ... regardless of whether it's your turn".
- Approach: an attack-chooser hook mirroring `block_decider`; a `Restriction`/static permission "may attack
  as though it had haste" and "may block while tapped" consulted in `attack_options`/`block_options`;
  per-object attack target in `move_to_destination`; assign trample damage after all non-trample
  assignments to shared blockers (or let the player order assignments).
- Size: M

## 14. gap-variants-misc: Grand Melee and range-of-influence fidelity, commander eligibility, ante primitives, small fidelity bugs

### G26. Grand Melee and range-of-influence fidelity
- Rules: CR 807.4 (several turns at once; each turn has its own cleanup step, CR 514.2, and its own
  "that turn" effects), 807.4i/807.4j (extra turns), 807.5b (a player with priority for several stacks
  chooses the stack for a spell or ability), 801.7 (triggers outside the range of influence don't trigger),
  614.10 / "skip that turn" effects for extra turns.
- Engine now (multiplayer/grand_melee.rs documents the first two as "known simplifications", lines 15-17):
  "until end of turn" effects end at the cleanup step of whichever marker's turn reaches it first, and mana
  pools empty whenever any marker's step ends; extra turns re-queued to `extra_before_next` or taken by the
  holder lose their "that turn" actions (grand_melee.rs:382-407 drops them); `begin_marker_turn`
  (grand_melee.rs:243-) never calls `skip::extra_turn_skipped` (only turn.rs:609 does), so Stranglehold /
  Gerrard's Hourglass Pendant don't apply on that path; spells and abilities cast with priority for several
  stacks always go on the stack of the turn being played (no 807.5b choice); one-shot delayed triggers
  (`once_matches`, triggers.rs:589-598) skip the 801.7 `trigger_in_range` filter that ordinary and
  repeating delayed triggers get.
- Approach: key "until end of turn"/"this turn" durations and mana-pool emptying to the marker whose turn
  created them; keep extra-turn actions with queue entries by id; call `extra_turn_skipped` when a marker
  begins an extra turn; ask for the stack per 807.5b; apply `trigger_in_range` to once-delayed matches.
- Size: M

### G27. Commander eligibility ignores abilities that work outside the game
- Rules: CR 903.3 (the commander must be a legendary creature card, or have text letting it be one),
  113.6c (an ability that says which zones it doesn't function in works everywhere else, "even outside the
  game and before the game begins").
- Engine now: `kw::partner::can_be_commander` (kw/partner.rs:210-224) looks only at the front face's printed
  characteristics, so a card that is a creature outside the battlefield through its own static ability
  is rejected; that static itself is also unsupported.
- Cards: Grist, the Hunger Tide ("As long as Grist isn't on the battlefield, it's a 1/1 Insect creature in
  addition to its other types", UNS). Ruling: "Grist, the Hunger Tide can be your commander as its first
  ability works before the game begins during deck construction."
- Approach: compute the card's characteristics with its own abilities that function outside the game
  (layers on a hypothetical object in the command zone) before testing eligibility; support the static.
- Size: S

### G33. Ante: anteing a permanent and exchanging ownership
- Rules: CR 407.3 (ante cards may add or remove cards from the ante zone or change a card's owner), 407.4
  (to ante an object is to put it into the ante zone from whichever zone it's in; only its owner can),
  108.3 (owner).
- Engine now: ante.rs provides the pregame ante (407.2), `ANTE_TOP` (ante the top card of a library),
  `GAIN_OWNERSHIP` ("You own target card in the ante") and `EXCHANGE_WITH_TOP`; there is no effect that antes
  a permanent or other object from its current zone, and none that exchanges the ownership of two objects
  (no hits for "exchange ownership" in src/).
- Cards (legal nowhere, so `mtg-tools unsupported` skips them; implementer reports listed them unsupported and
  no test uses them): Jeweled Bird ("Ante this artifact. If you do, put all other cards you own from the ante
  into your graveyard"), Tempest Efreet, Timmerian Fiends, Bronze Tablet ("Exchange ownership of the revealed
  card and ~"), Rebirth, Amulet of Quoz ("may ante the top card of their library. If they don't, ...").
- Rulings: Jeweled Bird "The card is exchanged for your entire contribution to the ante".
- Approach: an `ante` move cause usable on any object (owner check per 407.4) and an "exchange ownership"
  effect for two objects (owners swap; controllers follow from the move instructions on the cards); add tests
  with `GameConfig { ante: true }` (tests/cr/r407_ante.rs has the harness).
- Size: S

### G32. Small rules-fidelity bugs
- Graveyard "cards" counts include tokens: `Value::GraveyardSize` and `PlayerFilter::GraveyardSize`
  (eval.rs:1017-1019, 249) count every object in the graveyard zone; a token there until the next
  state-based action check isn't a card (CR 108.2b, 111.7). Affects threshold-style "seven or more cards
  in your graveyard" checks made mid-resolution (e.g. "Sacrifice a creature token. Then if you have seven or
  more cards in your graveyard ..."). Fix: count only cards. Size S.
- Several spell copies created at once are stacked in a fixed order: `Effect::CopySpell` (resolve.rs:854-865)
  loops `copy_spell` per object and per count without letting the controller order them (CR 405.3; with new
  targets the order matters). Cards: Display of Power, Thousand-Year Storm (copies with different targets),
  Gogo, Mister Fantastic. Fix: create all copies, then ask for their relative order (the copy-for-each-target
  path already does). Size S.
  Fixed (marked by gaps-inventory, Dec 2): the controller orders them; `tests/cr/r405_copies_order.rs`,
  `tests/cards/copies_ordered.rs`.
- A meld trigger on a copy of a meld card does nothing: `MELD_PAIR_CONDITION` (merge.rs:806-809) is false
  unless a real meld pair resolves, but the instruction "exile them, then meld them" should still exile both
  and leave them in exile (CR 701.42b-c: objects that can't be melded stay where they are, i.e. exiled).
  Size S.
- A "for each" instruction that creates a token in each pass creates them one pass at a time (found in the
  review of ruling-conflicts-11, Nov 19). Wurmquake ("Then for each opponent with three or more poison
  counters, you create another one of those tokens.") compiles to `Repeat { CreateToken }`, each pass its
  own creation: with Peregrin Took ("If one or more tokens would be created under your control, those
  tokens plus an additional Food token are created instead.") and three such opponents, a scratch test
  made 4 Wurms and 4 Foods. Its ruling (2023-02-04) has "then you create a number of tokens equal to the
  number of opponents with three of more poison counters and they enter the battlefield at the same time":
  one creation, so 2 Foods (the ruling is CITED for its first part, in
  `tests/cards/cards2_more_tokens_counters.rs`, with one poisoned opponent). Endless Ranks of HYDRA ("For
  each opponent, you create a 2/1 black Villain creature token with menace.") made 3 Foods for 3
  opponents the same way, while Brass's Bounty ("For each land you control, create a Treasure token.")
  creates its tokens together (Xorn adds one). Fix: one creation for one instruction's tokens, as one copy
  event for one instruction's copies (register `copy-for-each-one-copy-event`; myriad's and Tempting
  Contract's rulings say their "for each" tokens are created at the same time). Size S-M.
  Fixed (small-fixes-3, Nov 20): `for_each_events.rs` makes one instruction's tokens, counters and life
  gained one event in every shape (`Repeat`, per-player and per-object loops), register
  `for-each-tokens-counters-life-one-event` (provisional). Each part's own tokens stay a creation of their
  own when they're specified differently: tokens created attacking different players (Adeline, Stampede
  Surfer, myriad), and tokens a later instruction of the part refers to (Furygale Flocking's "that attack
  that opponent"; the review found that combining them gave all of Anointed Procession's extra tokens to
  the first opponent's part). Left: token copies of several objects are still one creation per kind, and a
  "for each" part compiled as one sequence of several actions (Tempt with Bunnies' draw and Rabbit) is
  performed per player (Seize the Spotlight's draw and Treasure, two instructions, makes one creation).
  Also found (review): Sacred Boon's "put a +0/+1 counter on that creature for each 1 damage prevented
  this way" compiles to one delayed trigger for each 1 damage prevented, each putting one counter, where
  the card has one delayed trigger putting them all.
- **Status (gaps-residual-2, Nov 20).** The graveyard-count bit was already fixed (`Value::GraveyardSize`,
  `PlayerFilter::GraveyardSize` and `multiplayer::zone_size` count only cards, CR 108.2b, 111.7) and tested
  (`tests/cr/r111_tokens_arent_cards.rs`); verified, with a test added for "creature cards" (a creature token
  isn't one). The meld bit was already fixed (`merge::meld_pair` finds a copy's meld result by the card it's
  named after; the instruction exiles both, and what can't be melded stays in exile, CR 701.42b-c) and tested
  with a Clone (`tests/actions/a701_042_meld.rs`); verified, with a test added for a token copy (Cackling
  Counterpart: both exiled, nothing melds, the token ceases to exist). Engine unchanged for both. The "for
  each" bit is small-fixes-3's (above).

### Residual: hashed links of acquired abilities (gaps-residual-2 part 2, closed Nov 20)
- Links of abilities a continuously reevaluated effect gives (`layers::acquired_ability`, "have"; the
  `ability_grants` "has all activated abilities of") were hashes of the ability's link and the granting
  objects' ids into 0x8000-0xbfff, so two grants to one object from objects whose ids differ by 0x4000 had the
  same link (CR 607.5: "They can't be linked to any other ability"). Now allocated per object acquiring them
  (`acquired_links.rs`: the object's next link the first time it acquires a given link from a given source,
  kept in the game and copied with it), so they can't collide and stay the same across recomputation. Tests:
  `tests/cr/r607_005_acquired_links.rs` (two Cryptolith Rites; Necrotic Ooze with two Sisters of Stone Death,
  each placed 0x4000 ids after the first). The gap is removed from docs/PROPERTIES.md "Remaining gaps".
  Release properties runs with the final code (after merging small-fixes-5, whose `PlayTerms::given_by_link`
  tells two instances of a gained ability apart by these links): snapshot 200 games and determinism 200
  games, no violations (also before the merge).

### Residual: liveness of object ids in the primitives (gaps-residual-2 part 3, closed Nov 20)
- Every zone change makes a new object (CR 400.7); the actions.rs primitives did nothing to an id of an object
  that had left, silently, so a stale id that should have been followed (CR 400.7j) or read as last known
  information went unnoticed. In debug builds the primitives now assert that the ids they act on are live
  (`liveness.rs`, `Game::assert_live`: move, tap, untap, destroy, sacrifice, put/remove counters, damage
  recipients, attach, unattach; a damage source may have left, it deals the damage as it last existed, CR
  608.2h), and code that knowingly holds ids of objects that may have left passes them through
  `Game::present` / `all_present` / `present_entity` (an instruction about an object that has left does
  nothing to it).
- Test suite (debug): 174 firings. 168 in the effect interpreter (`resolve.rs`: Destroy 17, Tap 7, Untap 4,
  DealDamage recipients 8, AddCounters 108, RemoveCounters 7, Attach 17), all instructions about an object
  that had left doing nothing as they should (the tests pin it): now explicit. 3 in the state-based actions,
  which moved again an object a replaced loss had already moved (Lich's Mirror, Exquisite Archangel; CR
  400.6): no effect, now not attempted. 1 in the untap step, which untapped a land returned "as you untap"
  (Undiscovered Paradise): no effect, now not attempted. 2 test errors: tests that destroyed an object that
  had already died (Aminatou at 0 loyalty, CR 704.5i; a Hill Giant dealt deathtouch damage, CR 704.5h), now
  asserting that it died. Reading the interpreter's other calls: AttachAsCreature and Unattach got the same
  treatment (an object that left would have been "unattached" as last known information).
- Every-card chunk in a debug build (`--from 0 --count 4000`, 3 threads): 4,000 cards, 8,000 games in 8,500 s;
  3 panics, all liveness assertions, 2 distinct paths: `Effect::PutCountersOf` ("double the number of +1/+1
  counters on that creature" after it died: Sword of Hours, Primordial Hydra; no rules effect, now explicit)
  and one engine bug: the payment planner reserved a cost's source only for {T}, {Q} and
  sacrifice/exile/return-self costs, so for Thopter Squadron's "{1}, Remove a +1/+1 counter from this
  creature", with Ashnod's Altar the only mana, it sacrificed the Squadron for the {1} and the counter cost
  then failed on the new object: the ability was offered though it couldn't be activated, and the attempt
  was reversed (CR 601.2g-h, 602.2b, 733.1; with another creature the planner sacrificed that one). Every
  cost part paid with the source now reserves it, and a part paid with a source that has left fails (for
  "sacrifice this" it counted as paid, which the reservation kept unreachable). 3 slow games (the 60 s
  cap, debug speed). The 3 panicking games pass after the fixes (`--names`).
- Properties fuzz in a debug build (`--properties --games 500 --jobs 3`, after merging origin): 500 games for
  each of the five properties. Rollback 500 held; determinism 498 and snapshot 499 held (the rest slow: the
  debug time limit). Replay: 497 held, 2 slow, 1 panic, a liveness assertion and an engine bug: turning a
  face-down permanent face up (megamorph) paid the {2} with a mana ability that sacrificed the permanent
  itself (Ashnod's Altar), then turned the departed object face up, put the megamorph counter on it, and
  succeeded. A special action that acts on its permanent once the cost is paid (turning it face up,
  unlocking a door) now pays keeping it (`special_actions::pay_keeping_source`, `SpendContext::keep_source`:
  no mana ability sacrifices it), is offered only if it can be paid so (`Game::can_pay_cost_keeping_source`,
  review), and if the permanent leaves anyway as the cost is paid it's reversed (CR 400.7, 116.2b, 702.37e,
  733.1); tests with Rattleclaw Mystic and Raven Guild Initiate; the game passes after the fix. Seat: 497
  held, 1 slow, 2 violations not from this item (see "Found, not fixed" below).
- Bugs found by the assertions: 2 engine bugs (the payment planner sacrificing a cost's source when the cost
  removes counters from it, so an activation that can't be completed was offered; a face-down permanent
  sacrificed for its own mana turned face up) and 1 found reading the cost code they pointed to
  (`CostPart::SacrificeSelf` counted as paid when the source had already left; now fails. The implementer
  called it unreachable; the review reached it: Withercrown's granted "you lose 1 life unless you sacrifice
  this creature" with the creature returned to its owner's hand before it resolved lost no life, CR 400.7,
  118.3, 118.12a; test in `tests/cr/r400_007_instructions_about_departed_objects.rs`); 0 compiler fixes; 2
  test errors. The other firings were instructions about
  objects that had left doing nothing as they should, now explicit (the SBA re-move and the untap included).
  The assertions stay (debug builds only).
- Review (Nov 20). Every site the item made an explicit no-op was logged with the test reaching it (223
  filtered ids over the engine tests): each is an instruction about an object that had left before it was
  carried out (a creature that died with its trigger on the stack, an Equipment gone before its attach), and
  none is an object an earlier part of the same effect moved (CR 400.7j: the Animate Dead family attaches to
  the returned creature, which `present` passes); the SBA and untap-step filters are behavior-preserving
  (`move_objects` and `untap` already did nothing to such ids). Problems found and fixed: (1) the check
  after paying a special action's cost reversed every special action whose source had left, though only
  turning a permanent face up and unlocking a door act on their source afterwards: sacrificing Volrath's
  Curse (or Damping Engine) itself to ignore its effect, a legal action that worked before (CR 116.2d,
  701.21a), was reversed; now only `pay_keeping_source` checks, and the Circling Vultures exception isn't
  needed (its discard goes through `special_actions::pay` like every action that doesn't act on its source
  afterwards). (2) Turning a face-down permanent face up and unlocking a door were still offered when only
  sacrificing that permanent could pay (the availability checks didn't keep the source; the
  `|| spend.keep_source` added to the planning check was dead code there). (3) The Thopter Squadron test
  caught bug 1 only through the debug assertion (in a release build it passed without the fix); it now
  asserts the ability isn't offered, and the Rattleclaw Mystic test what's offered; nothing reached the
  reversal of a special action whose permanent left during the payment (with the payment keeping it, only a
  cost part choosing the permanent itself does): test with Raven Guild Initiate returned for its own morph
  cost under Arcane Adaptation. The reservation of a cost's source is recorded under the existing policy
  `automatic-mana-payment` (docs/interpretations/stack-casting-costs.md), which the tests now cite. With
  the final code, 40 properties games in a debug build (rollback, snapshot, determinism, seat): all held,
  no panics.
- Part 4 of the item (Inquisitor Eisenhorn's "this way" trigger for a card drawn while casting, CR 121.8)
  moved to small-fixes-4, which landed it (`kw/reveal_first_draw.rs`, `tests/cr/r121_8_reveal_as_drawn.rs`).
- Found, not fixed then, fixed by small-fixes-6 (seat symmetry, `--properties --games 500`; not from this item: both reproduce
  identically, in a debug build, with the engine as it was without it, origin at 9a650bd6).
  Game 175 (4 players, seed 1000178, rotation 3): before the first turn the nameless face-down objects in
  the command zone (conspiracies) have different owners in the rotated game (`command[O240 "" own0 ...]`
  against `own3`): the canonical renaming pairs different objects, or the objects are placed differently.
  `cargo run --release -p mtg-sim -- --properties --property seat --seed 1 --only 175 --players 4
  --max-turns 40`. Game 405 (2 players, seed 1000408, rotation 1): at turn 17 an "Order objects entering
  the battlefield" decision lists Watchful Giant and Deepway Navigator in the opposite order (the answers
  give the same order, so only the listing differs; `actions.rs`, `order_simultaneous_entries` lists the
  simultaneous moves in the order they were proposed, probably an order of object ids, which differ between
  seats). `cargo run --release -p mtg-sim -- --properties --property seat --seed 1 --only 405 --players 2
  --max-turns 40`.
  Fixed by small-fixes-6: game 175's face-down objects weren't conspiracies but supplementary-deck cards
  (Attraction or scheme cards, which random decks can include; planes, the other face-down supplementary cards, are renumbered only in Planechase games). `shuffle_attraction_decks`,
  `shuffle_scheme_decks` and `shuffle_planar_decks` shuffled them with the game's randomness and made them
  new objects in seat order; they now go in APNAP order with each owner's randomness (`Game::rng_for`), and
  vanguards and conspiracies get their start-of-game timestamps in APNAP order (CR 613.7m; `variants::begin_game`
  used the command zone's order). Game 405: `order_simultaneous_entries` now lists each player's objects by
  owner in APNAP order, then creation order (register `simultaneous-entries-listed-by-owner-then-creation`).

### Residual: a repeatable mana ability is planned at most once per payment (sweep-nov20, closed Nov 20 by small-fixes-7)
- Rules: CR 601.2g "If the total cost includes a mana payment, the player then has a chance to activate
  mana abilities"; 605.3a "A player may activate an activated mana ability whenever they have priority,
  whenever they are casting a spell or activating an ability that requires a mana payment, ..." (no limit
  on how often while the ability's cost can be paid, CR 118.3); Skirk Prospector's ruling (2022-12-08,
  cited in `tests/rulings/r_p062_sacrifice_outlets.rs` with manual activations): "if you'd like to
  sacrifice multiple Goblins including Skirk Prospector for mana, be sure to sacrifice Skirk Prospector
  last."
- Engine now: the automatic payment (`mana_abilities.rs`: `sources_inner` lists one `ManaSource` per mana
  ability of a permanent, its sacrifice or exile candidates as one `sac_pool` with one `sac_count`; the
  `Planner` uses each source at most once) never activates a mana ability twice for one payment, although
  one whose cost doesn't tap or sacrifice its permanent can be activated again as long as its cost can be
  paid. `legal_actions` asks the same planner, so a spell or ability whose cost needs a second activation
  isn't offered. The only way around it is activating the mana abilities with priority first, which
  `legal_actions` doesn't list (mtg-api does; the sweep's focus agent activates only the focus card's).
  Old, not a regression: the planner has worked this way since at least the start of the visible history
  (Nov 19), and Inspired Ultimatum's games in the Nov 5 sweep didn't need it.
- Found by the Nov 20 every-card sweep (`docs/EVERY_CARD.md`): Inspired Ultimatum (card 13895) was never
  castable; in game 0 player 0 had from turn 17 Plains ×2, Island ×2 and a Mountain untapped and Prisms
  enough for {U}{U}{R}{R}{R}{W}{W} with Diamond Kaleidoscope ("Sacrifice a Prism token: Add one mana of any
  color."): `cargo run --release -p mtg-sim -- --every-card --from 13895 --count 1 --game 0 --log`.
  Scratch repros (run Nov 20, all fail; removed, since an open bug isn't pinned by `#[ignore]` tests):
  (1) Ashnod's Altar ("Sacrifice a creature: Add {C}{C}.") and two Grizzly Bears, no lands: Jayemdae Tome
  ({4}) isn't in `legal_actions`, and casting it anyway fails with both Bears left (expected: offered, and
  casting it sacrifices both Bears; with one Bears and two Wastes it is offered); (2) Diamond Kaleidoscope
  with two Prism tokens (made with its first ability) and untapped Plains ×2, Island ×2 and Mountain:
  Inspired Ultimatum isn't offered (expected: offered, paid with both Prisms); (3) Skirk Prospector
  ("Sacrifice a Goblin: Add {R}.") and two Raging Goblins: Ball Lightning ({R}{R}{R}) isn't offered.
- Cards (compiled or better) with a mana ability of that kind (no {T}, no mana in the cost; sacrificing or
  exiling other objects, removing counters, paying life): Ashnod's Altar, Phyrexian Altar, Thermopod,
  Krark-Clan Ironworks, Diamond Kaleidoscope, Skirk Prospector, Kykar, Wind's Fury, Utopia Mycon, Jungle
  Patrol, Squandered Resources, Food Chain, Titans' Nest, Workhorse, Crystalline Crawler, Cryptic
  Trilobite, Morselhoarder, Runaway Steam-Kin, Pentad Prism, Gemstone Array, Druids' Repository, Iceberg,
  Mana Cache, Rasputin Dreamweaver, Treasonous Ogre, Lord of the Forsaken, Ronin, Shadow Stalker (those
  with "Activate only once each turn", such as Mana Bloom, Wall of Roots and Kozilek's Translator, aren't
  affected). Their tiers don't show it: the checks never compare a payment with what the rules allow.
- Approach: list such an ability once per activation the payment could make (bounded by its candidates
  divided by what one activation takes, its counters, the life it costs, its remaining activations per
  turn or in all, and the cost's number of symbols; not for abilities with {T}, a mana cost, which
  `plan_with_filter` plans once, or a keyword limit such as exhaust), as `offer_sources` already lists one
  source per use of a special action; make the sacrifice check set-wide (a matching of all the planned
  activations' sacrifices and exiles to distinct objects, without the permanents that sacrifice themselves
  for mana: with copies, the pairwise `sacrifices_too_much_with` would let two creatures pay for two
  activations each of Ashnod's Altar and Phyrexian Altar, 6 mana; it already lets a Blood Pet ("Sacrifice
  this creature: Add {B}.") both sacrifice itself and be sacrificed to Ashnod's Altar, so with Blood Pet the
  only creature Worn Powerstone ({3}) is offered and the cast is then reversed, an over-offer of the kind
  listed under "Not engine rules gaps" below); use copies of one ability in order, so a failing search
  doesn't try their permutations; and in `pay_mana` keep the source of later activations, and what they
  need, out of each activation's sacrifice choices, as `mana_reserve` keeps a cost's own source (Skirk
  Prospector's ruling: it goes last). Tests: the three repros; Ashnod's Altar and Phyrexian Altar with two
  creatures pay {4} and not {5}; Skirk Prospector with two other Goblins pays {R}{R}{R} and is sacrificed
  last; Krark-Clan Ironworks with one other artifact pays {4}. Then re-sweep the cards above with
  `--names` (Inspired Ultimatum included). Size: S-M.
- Fixed (small-fixes-7): `sources_inner` lists such an ability once per activation (`repeat_bound`: at
  most one per unit of mana the cost takes, bounded by its candidates per activation, counters, life and
  remaining activations; once for {T}, a mana cost, sacrificing itself, an activation condition other than
  turn and step, or exhaust); the planner uses the copies in order (`Planner::prev_copy`), matches what all
  the planned activations sacrifice or exile to distinct objects (`match_sacrifices`, `Planner::
  sac_blocked_all`, replacing the pairwise check inside the planner; a permanent a planned ability
  sacrifices as itself is never also sacrificed, one a later activation needs only at or after that
  activation), and bounds the units those sources add by the objects left (`Planner::capacity`); `pay_mana`
  keeps the later activations' permanents, and what their costs need, out of each activation's sacrifice
  and exile choices (`kept_for_later`, `Game::mana_keep`). Register: `repeatable-mana-abilities-planned-
  per-activation`. Tests: `tests/cr/r605_003_repeatable_mana_abilities.rs` (the three repros; the two
  Altars with two creatures pay {4} and not {5}; Skirk Prospector sacrificed last; Krark-Clan Ironworks
  with one other artifact pays {4}; Blood Pet with Ashnod's Altar; Workhorse's counters and Treasonous
  Ogre's life bound the activations; two Ashnod's Altars and Molt Tender, the set-wide matching).
  Review (Nov 20): the matching took the planner's order of preference for the order of activation,
  so Molt Tender (tapped for mana, ranked after the Altars) couldn't be tapped and then sacrificed
  ({4} instead of {5}, pinned by the test as the answer): activations that take no other object now
  come first, then those whose permanent another cost could take (`Planner::exec_key`), and the plan
  is carried out in that order; and `plan_with_filter` planned a filter's cost and the rest apart, so
  Ashnod's Altar paying Celestial Prism's {2} and three Phyrexian Altar activations were planned with
  three creatures and the cast reversed (a regression of the repeats): the combined plan is matched
  too. Left: a creature convoked or improvised for the spell is still in the planner's sacrifice
  pools (`pay_mana` leaves it out when the cost is paid, so such a plan can fail and be reversed;
  convoke's default choice doesn't count the sacrifices either), a chain of consumers taking
  each other's permanents in an order other than the one `exec_key` gives isn't found (**fixed,
  engine-fixes-dec23's review**: `Planner::in_order`), and the plan
  for a cost's mana doesn't keep what the cost's own other parts sacrifice: Bone Splinters ({B},
  "As an additional cost to cast this spell, sacrifice a creature.") with Phyrexian Altar and one
  creature is offered and the cast reversed (on origin too), and since the repeats Fling ({1}{R})
  with Phyrexian Altar and two creatures likewise (castability is optimistic, register
  `castability-is-optimistic`: reversed per 733.1; with three creatures it's paid).
  Still not planned at all (other gaps, not repeats): mana abilities whose cost taps other untapped
  permanents ("Tap an untapped Elf you control", Birchlore Rangers, Heritage Druid, Urza, Lord High
  Artificer, Grand Architect, Seton, Relic of Legends, Meria, Baylen, Supportive Parents, The Cabbage
  Merchant), discards (Skirge Familiar) or exiles from hand (Cadaverous Bloom); and Squandered
  Resources, whose mana ("any type the sacrificed land could produce") is known only once the land is
  chosen, so `production_units` finds none while planning.
  Fixed (small-fixes-8, Nov 21): mana abilities whose costs tap other untapped permanents are planned
  (`ManaSource::tap_pool`; summoning-sick permanents and the permanent itself included, per Heritage
  Druid's, Birchlore Rangers' and Urza's rulings; after the permanents' own tapping for mana), and so
  are discards (not at random) and exiles from the player's hand (last resort, like a sacrifice; the
  player picks the card as the cost is paid); what all the planned activations sacrifice, exile,
  discard or tap is one matching (`match_sacrifices`: a permanent tapped for its own mana or
  sacrificed as itself is never tapped for another cost; one object pays only one cost). Squandered
  Resources and Food Chain are listed once per object their costs could take, with that object's mana
  (`depends_on_cost_object`, `ManaSource::exact`; the activation is then offered only that object),
  and the plan drops such activations while the rest still pays (`fewer_objects`: Food Chain exiles a
  Grizzly Bears alone for {2}{G}, not a Memnite too). Food Chain added only one mana even activated by
  hand: a mana ability's effect didn't see what its cost exiled (`COST_EXILED`); the mana ability's
  activation now records what its cost moved (CR 400.7j, `zones::record_cost_moved`). The cost's own
  other parts are matched after the mana abilities (`cost_needs.rs`, `SpendContext::cost_needs`): Bone
  Splinters with Phyrexian Altar and one creature, and Fling with two, aren't offered (with one more
  creature they're paid); a spell in a hand or graveyard isn't discarded or exiled for its own mana.
  An attempt made anyway falls back to planning the mana alone (`pay_mana`), so it's reversed after
  its mana abilities as before (the 733.1 tests that reach library actions through Fling and Ashnod's
  Altar keep doing so).
  What convoke or improvise taps is in no mana ability's cost (`sources_inner`), and the default
  convoke and improvise choices judge the whole rest of the cost with those creatures or artifacts kept
  out (`convoke::payable_once_tapped`); convoke's default also leaves creatures out one at a time when
  tapping all of them leaves the rest unpayable. Register: `mana-abilities-planned-with-the-objects-
  their-costs-take` (and `automatic-mana-payment`, `default-cost-helpers`, `castability-is-optimistic`
  updated). Tests: `tests/cr/r605_003_mana_abilities_with_other_resources.rs`,
  `tests/cr/r601_002g_mana_abilities_before_other_costs.rs`. Partial sweep (`--names`, 411 cards:
  the mana abilities above, the repeatable ones, and spells with additional sacrifice, discard, exile,
  tap or return costs, convoke or improvise): no failures, no tier drops; Food Chain, Seton, Supportive
  Parents and The Cabbage Merchant became verified; Ritual of the Machine wasn't cast in its two games
  (its decks are mono-black: no nonartifact, nonblack creature to target appeared in either game, the
  review found; with `--games-per-card 8` it is cast), recorded as fuzz-cast. Review (Nov 21): mana of
  one type the ability chooses as it resolves ("Add three mana of any one color.", Food Chain's X,
  "any one type that land could produce", Cadaverous Bloom's "{B}{B} or {G}{G}") was planned as units
  each of any type (old), so Gilded Lotus alone offered a {G}{U} spell and the cast was reversed, and
  with an Island it couldn't pay Bounding Krasis ({1}{G}{U}) it offered (the plan took {U} from the
  Lotus too); the planner now pays with such units as one type (`ManaSource::one_type`,
  `Planner::one_kind`; not while mana may be spent as though it were another type). And a mana
  ability's "If ..., add ... instead" was planned with the "instead" mana whatever its condition (old:
  `production_units` took the `then` branch), so Urza's Tower alone was planned as {C}{C}{C} (a {3}
  spell offered, then reversed), River of Tears before a land play as {B} (a {U} spell not offered),
  Incubation Druid without a counter as three mana (13 cards); the condition now picks the branch
  (`if_branch`). Tests: `mana_of_any_one_color_is_planned_as_one_color`,
  `a_mana_abilitys_instead_is_planned_by_its_condition`. Left: a chain of consumers taking each
  other's permanents in an order other than `exec_key`'s isn't found (optional part 5, not done;
  **fixed, engine-fixes-dec23's review**: `Planner::in_order`); an
  object tapped for one planned cost and then sacrificed for a later one (tap an Elf for Heritage
  Druid, then sacrifice it to Phyrexian Altar) isn't planned (under-offered, never reversed); the
  castable-spells list still assumes every convoke or improvise candidate is tapped and none is also
  sacrificed for mana, and counts restricted mana for any spell (`castability-is-optimistic`); a
  per-object source's mana is planned without the replacement effects and triggered mana abilities
  of tapping it (**fixed, engine-fixes-dec23**); "Add one mana of each of two different colors"
  (`ManaProduction::DistinctColors`) is planned as units of any colors, the same color twice included
  (**fixed, engine-fixes-dec23's review**: `production_ways`).

### Handed over by register-sweep-2 (Dec 2): plain bugs its sweep found, not fixed there

Work item register-sweep-2 read every "Remaining", "Noticed", "Latent" and "For the user" passage
written since Nov 10 (report: docs/agents/reports/register-sweep-2.md). Differences the CR, the
Oracle text or a ruling settles plainly are bugs, not readings; these were too large for that item
or have no card to test them with, and gaps-inventory (running in parallel) may merge them with its
own entries. The latent ones from docs/MUTATION.md's "Latent, not fixed" lists and the yield rows
(simultaneous.rs L1–L4, L6, L7; permissions.rs' static permission identified by its source and
`choose_cast_permission`'s default; triggers.rs L4, C1's `FirstTimeEachTurn` form and C5's
referenced records; replacement.rs batch 4; small-fixes-8's "Left"; Tempt with Bunnies and Sacred
Boon) are gaps-inventory's own sweep and aren't repeated here. Not gaps: triggers.rs L1 and L3,
which gaps-inventory's brief lists with L4, are judgment calls (docs/MUTATION.md calls them so),
registered by register-sweep-2 as provisional readings of the engine as it is,
`phase-out-look-back-includes-attachments` and `entering-event-includes-its-controller-for-range`.
Both are decided since (Dec 23): the first kept by the coordinator, the second switched by the user.

- **North Star and Phyrexian mana symbols** (verified card; found by decision-audit-1, Nov 20, its
  "For the user" point 6). North Star: "For one spell this turn, you may spend mana as though it were
  mana of any type to pay that spell's mana cost. (Additional costs are still paid normally.)"
  CR 107.4f: "Phyrexian mana symbols are colored mana symbols: {W/P} is white, ... A Phyrexian mana
  symbol represents a cost that can be paid either with one mana of its color or by paying 2 life.
  ..."; 609.4b: "If an effect allows a player to spend mana “as though it were mana of any [type or
  color],” this affects only how the player may pay a cost. It doesn't change that cost, and it
  doesn't change what mana was actually spent to pay that cost. ..." So with the permission any mana
  pays a Phyrexian symbol of the spell's mana cost (as mana of its color), and 2 life still does.
  Engine now: `cards/north_star.rs` (`convertible`) turns colored, hybrid and colorless symbols into
  generic mana but leaves Phyrexian ones as they are ("the engine has no symbol for 'one mana of any
  type or 2 life'", disclosed in register entry `one-spell-spend-permission`), so a {W/P} symbol can
  be paid only with white mana or 2 life. Repro: North Star's permission, a spell with {W/P} in its
  mana cost, only red mana and 1 life: the cast isn't offered. Needs a symbol (or a payment rule) for
  "one mana of any type, or 2 life". Size S–M.
  **Fixed (gaps-fixes-1, Dec 2, `8fef869`):** `ManaSymbol::PhyrexianAny` ("one mana of any type, or 2
  life"; it keeps the colors so the way announced for the original symbol, CR 601.2b, still applies)
  is what a Phyrexian symbol becomes under North Star's permission and under every permission to
  spend mana as though it were mana of any type or color (`cost_rules::pay_with_any_mana`: Gonti-style
  exile permissions too). Tests: `tests/cards/m_north_star.rs`
  (`a_phyrexian_symbol_may_be_paid_with_mana_of_any_type_or_still_with_life`,
  `a_hybrid_phyrexian_symbol_may_be_paid_with_mana_of_any_type`), `tests/cr/r601_cast_permissions.rs`
  (`a_phyrexian_symbol_is_paid_with_mana_of_any_type_or_2_life_under_such_a_permission`); register
  `one-spell-spend-permission` updated. Review (`4882f11`): the hybrid test also pins the way announced
  for {G/W/P} (2 life, or mana of any type), and the announcement of 2 life is matched in the
  announcement's numbering when a colored reduction drops announcements.
- **A per-player required target that must differ from another required target** (no card; work
  item ruling-conflicts-7's "Remaining gaps", Nov 12): `stack::required_slots` leaves per-player
  slots out of the check that a spell's required targets can be chosen together (CR 601.2c: "... The
  same target can't be chosen multiple times for any one instance of the word “target” on the
  spell. ..."; 115.3), so a spell with "for each opponent, target creature that player controls"
  and "another target creature" in the same instruction would be offered when only one creature can
  be chosen for both, and then reversed (CR 733.1). No card has the shape.
- **CR 510.4 for a creature with first strike joining combat after the first-strike damage step**
  (no card; work item engine-audit-1's combat area, yield row of Nov 13): "... The only creatures that
  assign combat damage in that step are the remaining attackers and blockers that had neither first
  strike nor double strike as the first combat damage step began, as well as the remaining attackers
  and blockers that currently have double strike. ..." An existing creature that had first strike as
  the first step began and becomes an attacking or blocking creature afterwards assigns no damage in
  the second step; the audit found the engine doesn't check that (it looks at whether the creature
  dealt first-strike damage). No card makes an existing creature attack or block after the
  first-strike step. **Fixed (gaps-fixes-2, Dec 3, `83d489d`; GI20).**
- **State-based actions performed before the check's zone changes, and destroy replacements executed
  before them** (no realistic case; work item engine-audit-1's sba-copy area, yield row of Nov 12).
  CR 704.3: "... performs all applicable state-based actions simultaneously as a single event. ..."
  The engine performs some state-based actions before the zone changes of the same check (dungeon
  completion, daybound's day and transform, the space sculptor, battle protectors, "start your
  engines!" speed, archenemy and planechase), which could change last known information (Gomif, Fast
  Racer's power is its controller's speed, seen only if it dies in the check that first gives that
  player speed), and executes destroy replacements (regeneration, umbra armor) before the check's
  moves, so the Aura umbra armor destroys leaves as a separate event.
- **Delayed triggered abilities aren't stamped with the events seen as they triggered** (no card;
  work item ruling-conflicts-12's "Noticed", Nov 19): `Game::seen_as_triggered` stamps the pending
  triggers `detect_triggers` and `check_batch_triggers` create, not `delayed_pending`'s, so a delayed
  ability with an "if it's the first time ... this turn" condition would count this turn's events as
  it resolves, against register entry `first-time-is-about-the-trigger-event` (decided by the user,
  Nov 20). No delayed ability has such a condition.
- **Two chosen values in one effect share one choice** (no card; work item user-decisions-nov10's
  review, yield row of Nov 10: "two OfChosen values in one effect would share one choice").
- **Grand Melee's simultaneous turns keep separate event lists, which "for as long as" periods'
  positions don't tell apart** (work item ruling-research-1's "Remaining gaps", Nov 20; with G26).
- **Myr Welder with two Unstable Amulets imprinted** (work item mutation-2's permissions.rs run, Nov
  20, "found and not fixed"): ending one Amulet ability's permissions ends the other's, since grants
  are told apart by source object only (CR 607.1c, 607.5). Fixed by small-fixes-5 before this list
  was written (docs/MUTATION.md: `PlayTerms::given_by_link`, register `until-another-per-ability-instance`,
  `tests/cr/r607_005_until_another_instances.rs`; gaps-inventory's GI28).

---

## Inventory since Nov 10 (gaps-inventory, Dec 2)

Swept (work item gaps-inventory): finish-line-review-1's C9 list (items 1–7 and its "Possible" paragraph), the
"Remaining", "Left", "Not done", "Latent, not fixed", "Still not planned" and "Residual" passages of the items and
docs/MUTATION.md sections written since Nov 10, the docs/agents/yield.tsv rows since Nov 10, and
docs/rulings-uncovered.tsv. A **confirmed gap** is the engine doing something the CR, the Oracle text or a ruling
settles differently; a difference that is a reading of a silent or ambiguous rule is listed under "Readings" (for
register-sweep-2), dead code under "Cleanup". Tiers are from docs/verified-cards.tsv (base `ef540ad`). Ids GI01–GI30
are this section's; "open" means not fixed when this inventory was written (fixes are marked on the entry).

### Confirmed gaps on verified cards (fixed first)

- **GI01. Uphill Battle reads the entering controller, not who played the creature.** Oracle: "Creatures played by
  your opponents enter tapped." CR 701.18b: "To play a card means to play that card as a land or to cast that card
  as a spell, whichever is appropriate." The compiled replacement (`etb_replacement_grammar.rs`,
  `s_played_enter_tapped`) filters the entering creature by `ControlledBy(Opponent)` as it would exist on the
  battlefield, so a creature an opponent cast that enters under Uphill Battle's controller (Gather Specimens: "If a
  creature would enter the battlefield under an opponent's control this turn, it enters under your control
  instead."; Xantcha, Sleeper Agent: "Xantcha enters under the control of an opponent of your choice.") doesn't
  enter tapped, and one Uphill Battle's controller cast that enters under an opponent's control does. Repro: P1
  controls Uphill Battle; P0 casts Xantcha choosing P1: it enters untapped under P1 (expected tapped: P0 played it).
  Cards: Uphill Battle (verified); Gather Specimens, Xantcha (compiled). Source: engine-audit-1/replacement's
  "Remaining" (yield row, Nov 12); C9 item 5.
  **Fixed (gaps-inventory, Dec 2):** the condition is on the player who played it, not the entering controller: a
  resolving creature spell's caster (`Filter::CastBy`, so a spell whose control changed on the stack, Aethersnatch,
  was still played by its caster; the implementer's first fix read the spell's controller as it resolves, the review
  made it exact and dropped its provisional deviation) or the player playing the land (the event's player). Tests:
  `tests/cr/r701_018b_played_by.rs`; `tests/cr/r614_012_land_played_from_another_players_graveyard.rs` keeps its
  614.12 check of the entering land's controller with Frozen Aether.
- **GI02. The Mimeoplasm's "enters as a copy" is ordered as an ordinary replacement (616.1e), not a copy effect
  (616.1c).** CR 616.1c: "If any of the replacement and/or prevention effects would cause an object to become a copy
  of another object as it enters the battlefield, one of them must be chosen. If not, proceed to rule 616.1d."
  Essence of the Wild's ruling (2011-09-22): "Replacement effects that modify how a creature enters are applied in
  the following order: first control-changing effects (such as Gather Specimens), then copy effects (such as the
  abilities of Essence of the Wild and Clone), then all other effects." The hand-written ability
  (`cards/the_mimeoplasm.rs`) is an `AsEnters(Custom)` effect, which `replacement.rs` `repl_class` ranks 4 (616.1e),
  so an "enters with" effect of another permanent can be applied first: with Metallic Mimic naming Ooze, The
  Mimeoplasm entering as a copy of Grizzly Bears can be given the Mimic's counter (Metallic Mimic's ruling,
  2017-02-09: "It won't get a +1/+1 counter if it enters the battlefield as a copy of a non-Shapeshifter ..."), and
  Essence of the Wild's copy effect always comes first, so The Mimeoplasm can't exile two cards and get the counters
  before becoming an Essence. Cards: The Mimeoplasm (verified). Source: engine-audit-1/replacement's "Remaining";
  C9 item 5.
  **Fixed (gaps-inventory, Dec 2):** `KeywordRules::custom_effect_enters_as_copy` (The Mimeoplasm's custom effect
  says it makes a copy), so `repl_class` ranks it with the copy effects (616.1c): with Essence of the Wild, its
  controller chooses either copy effect first (The Mimeoplasm's first: an Essence with the counters). Tests:
  `tests/cr/r616_001c_mimeoplasm_is_a_copy_effect.rs`.
  (Since deep-review-dec25-2, Dec 25: an Essence without them, by the user's decision;
  register `enters-with-if-it-copied-lost-to-a-later-copy-effect`.)
- **GI03. Hardened Scales adds one counter per player putting counters as a creature enters (tribute).**
  `actions.rs` `perform_move` merges the counters a permanent enters with by kind and by the player who puts them
  (CR 122.6a: "If an object enters the battlefield with counters on it, the effect causing the object to be given
  counters may specify which player puts those counters on it. ..."), and replaces each part as its own event, so a
  tribute creature whose tribute is paid (CR 702.104a: "That player may put an additional N +1/+1 counters on it as
  it enters.") entering with other +1/+1 counters (Master Biomancer, riot, Metallic Mimic) gets one more counter from
  Hardened Scales for each player. Hardened Scales' ruling (2023-09-01): "If a creature you control would enter the
  battlefield with a number of +1/+1 counters on it, it enters with that many plus one instead."; CR 614.5: "A
  replacement effect doesn't invoke itself repeatedly; it gets only one opportunity to affect an event or any
  modified events that may replace that event." Recorded in the deviation
  `entering-counter-modifiers-after-enters-with` ("accepted for now, to be fixed later", the user, Nov 12) as
  "Counters of one kind that different players put (tribute's opponent, CR 122.6a) are separate events, so Hardened
  Scales adds one to each." Cards: Hardened Scales (verified), every tribute creature with another "enters with"
  +1/+1 effect. Source: engine-audit-1/replacement's "Remaining"; C9 item 5.
  **Fixed (gaps-inventory, Dec 2):** a later player's part of a kind already proposed is replaced with the effects
  that add to the number ("that many plus one") which could apply to the first part left out
  (`Game::replace_later_entering_counters`), so Hardened Scales adds one in all; the parts stay apart for the effects
  that depend on who puts the counters (Vorinclex). Register `entering-counter-modifiers-after-enters-with` and
  `entering-counters-one-event` updated. Test: `tests/cr/r614_005_tribute_counters_one_entry.rs`.
  (Since research-settled-1, Dec 23, the deviation itself is fixed, `src/entering_counters.rs`: such effects are
  ordered among the "enters with" effects, each applied once to the whole entry. Since user-decisions-dec23-d the
  counters are one event whoever puts them, `src/counters_together.rs`, and the permanent's controller chooses the part
  that gets the one more.)
- **GI04. Thorn Elemental's "as though it weren't blocked" isn't offered once the attacked planeswalker has left.**
  Oracle: "You may have this creature assign its combat damage as though it weren't blocked." `combat.rs` asks only
  while the creature still attacks something (`target.is_some()`), so a blocked Thorn Elemental whose planeswalker
  left must assign its damage to its blockers. CR 510.1b: "An unblocked creature assigns its combat damage to the
  player, planeswalker, or battle it's attacking. If it isn't currently attacking anything (if, for example, it was
  attacking a planeswalker that has left the battlefield), it assigns no combat damage." Taken as though unblocked,
  it assigns none: a choice the card gives (the blockers are dealt no damage). Thorn Elemental's ruling
  (2018-04-27): "When assigning combat damage, you choose whether you want to assign all damage to blocking
  creatures, or if you want to assign all of it to the player or planeswalker this creature is attacking." Cards:
  Thorn Elemental (verified), and every other "as though it weren't blocked" source
  (`kw/assign_as_though_unblocked.rs`). Source: engine-audit-1/combat's "Remaining"
  (Nov 13); C9 item 6.
  **Fixed (gaps-inventory, Dec 2):** asked whenever it's blocked, attacking something or not: as though unblocked, it
  then assigns nothing. The implementer's fix skipped the question when no creature blocked it anymore either (both
  answers assign nothing), against the decided policy `questions-only-for-a-choice` ("With two or more it asks, even
  when every option leads to the same result"); the review asks then too. Tests:
  `tests/cr/r510_001b_as_though_unblocked_attacking_nothing.rs`.
- **GI05. Word of Command: the controller can't choose which lands get tapped.** Ruling (2009-10-01): "You do get
  to choose which lands get tapped. You can make them choose an optional mana generating ability of the land that
  they tap, such as making them tap and sacrifice the land instead of just tap it." The card played during the
  resolution is paid by the automatic payment (`mana_abilities.rs`), with no decision; a player chooses mana
  abilities only by activating them with priority, which no one has during the resolution. CR 601.2g: "If the total
  cost includes a mana payment, the player then has a chance to activate mana abilities (see rule 605, "Mana
  Abilities")." Cards: Word of Command (verified). Source: docs/rulings-uncovered.tsv (rulings-P115); C9 item 3.
  **Fixed (gaps-inventory, Dec 2):** before the chosen card (not a land) is played, the controller picks the player's
  lands one at a time and which mana ability of each (`player_control::choose_lands_to_tap`); none picked pays the
  rest automatically. The lands-only mana restriction now follows the card onto the stack (`CARD_BEING_PLAYED`).
  Activations that leave the card unable to be cast are reversed with the attempt and the card is paid
  automatically (review: Karplusan Forest's {C} and a Mountain's {R} kept Grizzly Bears in hand, lands tapped, against
  the ruling "You must order your opponent to play the chosen card if it is possible to do so."; CR 601.2, 733.1).
  Register `word-of-command-lands-chosen-before-the-card-is-played` (provisional: the activations come just before
  the cast rather than at 601.2g). Tests: `tests/rulings/r_p115_word_of_command.rs`; the ruling is now cited and
  removed from docs/rulings-uncovered.tsv.
- **GI06. Green Sun's Zenith: no record of who shuffles.** Ruling (2016-06-08): "If you own Green Sun's Zenith, but
  an opponent casts it (due to Knowledge Pool's effect, for example), that opponent searches their library for an
  appropriate creature card, then shuffles that library. That opponent then shuffles Green Sun's Zenith into your
  library. You won't shuffle any library in this case." `Event::Shuffled { player }` records only whose library was
  shuffled (`game.rs` `shuffle_library`), and "shuffle their library" triggers (Psychogenic Probe: "Whenever a spell
  or ability causes a player to shuffle their library, this artifact deals 2 damage to that player.") read it as
  that player shuffling: P0's Psychogenic Probe deals P0 2 damage when an opponent shuffles P0's Green Sun's Zenith
  into P0's library. The same holds for every "shuffle [object] into its owner's library" instruction its controller
  performs on another player's card (the Zeniths, the Beacons, Omen spells: "If a spell is cast as an Omen, its
  controller shuffles it into its owner's library ...", 2025-04-04). Cards: Green Sun's Zenith (verified), Psychogenic
  Probe (verified), Cosi's Trickster, Psychic Surgery, Widespread Panic. Source: docs/rulings-uncovered.tsv
  (rulings-P168; its ruling is cited by `tests/rulings/r_residue_misc_2b_control.rs`, which can't check the last
  sentence); C9 item 4.
  **Fixed (gaps-inventory, Dec 2):** "shuffle [object] into its owner's library" (`Effect::ShuffleInto`) is shuffled by
  its controller (`shuffle_rules::shuffle_into`'s `by`, `Game::shuffle_library_by`); another player's library shuffled
  so is `Event::ShuffledByAnother`, which no "shuffles their library" trigger sees. Register
  `shuffle-into-owners-library-by-the-instructions-player`. Tests: `tests/rulings/r_residue_misc_2b_control.rs`. A
  resolving Omen spell another player controls is shuffled in by its controller too (review; CR 720.3d: "As an Omen
  spell resolves, its controller shuffles it into its owner's library ..."; `actions.rs` `shuffled_by`;
  `tests/cr/r720_omen_cards.rs`). Left: Teferi, Temporal Pilgrim's "they shuffle each nonland permanent they control
  into its owner's library" (compiled) is each owner's shuffle, where the named player shuffles another owner's library
  for a permanent they control but don't own (`Effect::ShuffleIntoLibrary` has no shuffler apart from the library's
  player); the "shuffle it into its owner's library instead" replacement effects (Darksteel Colossus, ...) are a
  reading, under "Readings" below.
  **Leftover fixed (gaps-fixes-1, Dec 2, `e33fb2f`):** the subjectless "shuffle [object] into its
  owner's library" that `p_shuffle_object` parses ("each nonland permanent ...", "target nontoken
  permanent you control", "enchanted creature") is now `Effect::ShuffleInto`, the instruction's
  player's shuffle, as the basic forms were: Teferi, Temporal Pilgrim's target opponent shuffles every
  library, another owner's included; "Their owners shuffle those cards into their libraries" (The Three
  Seasons) stays each owner's. `Effect::ShuffleInto` now also records what it moved (as
  `ShuffleIntoLibrary`). Test: `tests/cr/r701_024a_named_player_shuffles_owners_libraries.rs`; register
  `shuffle-into-owners-library-by-the-instructions-player` extended.

### Confirmed gaps on compiled and round-trip cards

- **GI07. Tempt with Bunnies' "for each" part made of two actions is performed per player.** The user's decision
  `for-each-tokens-counters-life-one-event` (Nov 20: "One event, in every shape: the same tokens one instruction
  creates for one player are one creation", the tempting offers' part for you included, against the reading of their
  rulings, 2024-07-26 for Tempt with Bunnies: "Then the effect happens again for you a number of times equal to the
  number of opponents who accepted."). The part ("you draw a card and you create a 1/1 white Rabbit creature token")
  compiles to one sequence repeated per accepting opponent, each pass its own token creation (Anointed Procession,
  Peregrin Took apply once per pass), where a single-action part is one event (Tempt with Glory's counters, as the
  entry says) and Seize the Spotlight's two instructions make one creation. Cards: Tempt with Bunnies (compiled). Source: G32
  (small-fixes-3's "Left"); C9 item 7.
  **Fixed (gaps-fixes-1, Dec 2, `a79e9cc`):** a "for each [player] who does" part made of several
  independent instructions (draw, tokens, counters, life) is compiled as one `If` per instruction
  inside the per-player loop (`followup_each_player::independent_instructions`), each performed for
  every opponent who accepted after the opponents' own parts, as Seize the Spotlight's: your Rabbits
  are one creation. Test: `tests/rulings/for_each_one_event.rs`
  (`tempt_with_bunnies_your_rabbits_for_each_opponent_who_does_are_one_creation`).
- **GI08. Token copies of several objects are one creation per kind.** small-fixes-3's "Left": "token copies of
  several objects are still one creation per kind" (one instruction, one event: register
  `for-each-tokens-counters-life-one-event`, provisional, and `copy-for-each-one-copy-event`). Not re-checked here.
  Source: G32; C9 item 7.
  **Re-checked and fixed (gaps-fixes-1, Dec 2, `a79e9cc`):** still a gap (Clone Legion with Peregrin
  Took made a Food per kind). Each kind is still replaced on its own, but an effect that adds a fixed
  number of tokens (`PlusTokens` with a fixed count, `Add` of a fixed amount) gets one opportunity for
  the instruction's creation (`Game::replace_later_token_kind`, as `replace_later_entering_counters`
  for GI03); doubling, "that many" more and effects changing the tokens still apply to each kind. Test:
  `tests/rulings/for_each_one_event.rs` (`clone_legions_copies_of_different_creatures_are_one_creation`).
  Review (`4882f11`): only the adders that could apply to the first kind were left out, so one that
  couldn't (Stridehangar Automaton's "If one or more artifact tokens would be created ...", the first
  copy not an artifact) added a Thopter to each later kind; now those that could apply to any earlier
  kind, or to what it became (Peregrin Took's Food is an artifact token), are left out. Test:
  `clone_legions_copies_get_one_thopter_from_stridehangar_whichever_kind_is_first`. Still open: several
  kinds named in one create instruction ("Create a 1/1 green Snake creature token, a 2/2 green Wolf
  creature token, and a 3/3 green Elephant creature token.", Bestial Menace) compile to one
  `CreateToken` each, separate creations entering one after another (with Peregrin Took, three Foods):
  listed for gaps-fixes-2.
- **GI09. Sacred Boon compiles one delayed trigger per point of damage prevented.** Oracle: "At the beginning of the
  next end step, put a +0/+1 counter on that creature for each 1 damage prevented this way." One delayed triggered
  ability puts all the counters (one event); the compiled form makes one delayed trigger per point, each putting one
  counter (Hardened Scales adds one to each). Cards: Sacred Boon (compiled). Source: G32 (small-fixes-3's review);
  C9 item 7.
  **Fixed (gaps-fixes-1, Dec 2, `7c2a8dc`):** Sacred Boon and Scars of the Veteran create one delayed
  trigger as the spell resolves (`oracle/patterns/prevented_this_way_delayed.rs`), which puts as many
  counters as the spell's prevention effects prevented (`kw/damage_prevented_this_way.rs`, from
  `Event::DamagePrevented`), one event. Register `delayed-counters-for-damage-prevented-this-way`
  (provisional). Test: `tests/cards/prevented_this_way_one_delayed_trigger.rs`.
- **GI10. Kathril, Aspect Warper: no keyword counters for hexproof variants.** Ruling (2020-06-23): "If cards in your
  graveyard have multiple hexproof abilities (such as hexproof, hexproof from white, and hexproof from black), a
  counter of each variant kind will be put onto a creature." Keyword counters exist only for the kinds CR 122.1b
  lists (`layers.rs` `KEYWORD_COUNTERS`), and the compiled check `HasKeyword(Hexproof)` matches any variant, so one
  hexproof counter is put. Cards: Kathril (compiled). Source: docs/rulings-uncovered.tsv; C9 item 3.
  **Fixed (gaps-fixes-1, Dec 2, `42338b8`):** keyword counters of a variant ("hexproof from white",
  CR 122.1b: "as well as any variants of those keywords") exist (`layers::keyword_counter`,
  `keyword_counter_name`); Kathril's hexproof instruction puts a counter of each hexproof variant the
  creature cards in the graveyard have (`kw/keyword_variant_counters.rs`), each counted for the +1/+1
  counters. Before, a card with only hexproof from black gave a full hexproof counter. Test:
  `tests/rulings/kathril_hexproof_variants.rs`. Not done: Indominus Rex, Alpha's "The same is true for
  ... hexproof ..." (an "enters with" replacement) still gives one hexproof counter for any variant.
  Review (`4882f11`): "Hexproof from each color" (Breaker of Creation, five abilities) gave no counter,
  its variants unnamed; now a counter for each color (test
  `hexproof_from_each_color_is_a_variant_for_each_color`).
- **GI11. Henzie "Toolbox" Torre: a modal double-faced card's back face can't be cast with the blitz Henzie grants.**
  Ruling (2022-04-29): "If the back face of a modal double-faced card is a creature with mana value 4 or greater, you
  may cast it using the blitz ability granted by Henzie." A spell is cast with one `CastMethod`, and the back face is
  `CastMethod::Half`. Cards: Henzie (round-trip). Source: docs/rulings-uncovered.tsv; C9 item 3.
  **Fixed (gaps-fixes-1, Dec 2, `701176b`):** a cast option carries its face apart from its method, so
  the keywords static abilities give spells as they're cast are computed again with a modal
  double-faced card's back face characteristics (`next_spell::cast_grant_keywords_as`) and their ways
  of casting it offered for that face (`kw::cast_options`). Test:
  `tests/rulings/henzie_blitz_back_face.rs` (Kianne // Imbraham).
- **GI12. Tolarian Contempt: other players aren't told top or bottom.** Ruling (2023-05-12): "Every player gets to
  know whether a card is going to the top or bottom of any library." The owner's choice is a `ChooseOption` only that
  player sees; neither `Event::ZoneChange` nor mtg-api's event feed records a library position. Cards: Tolarian
  Contempt (round-trip). Source: docs/rulings-uncovered.tsv; C9 item 3.
  **Fixed (gaps-fixes-1, Dec 2, `199697d`):** a card put into a library at a position is followed by an
  `Event::Custom` (`zones::PUT_ON_TOP`, `PUT_ON_BOTTOM`, `PUT_FROM_TOP`) that mtg-api's event feed
  describes to every player ("a hidden card was put on the bottom of P1's library"), naming the card
  only to those who could see it. Test: `crates/mtg-api/tests/hidden_info.rs`
  (`every_player_is_told_whether_a_card_goes_to_the_top_or_bottom_of_a_library`).
  Review (`73dc382`): two more problems with the card. (1) Its per-player targets were moved by one
  `ChooseOne` of the first target's owner, so a second opponent never chose and their creature went
  where the first chose (ruling, 2023-05-12: "Each affected creature's owner chooses whether to put it
  on the top or bottom of their library."); it compiles now as Aetherspouts' "For each attacking
  creature, its owner puts it ..." (each owner chooses for each creature, then one simultaneous move).
  Tests: `tests/rulings/tolarian_contempt_each_owner_chooses.rs`. (2) The feed listed the events of one
  simultaneous move in the order the cards were put into the library, so other players learned how an
  owner arranged several cards put into the same position (CR 401.4; ruling: "other players don't get
  to know the relative order of those cards"); within a batch, mtg-api now lists those arrivals by their
  previous ids (`events::hide_arranged_library_order`). Test:
  `the_order_of_cards_put_into_the_same_library_position_at_once_is_hidden`.
- **GI13. C1's `FirstTimeEachTurn` form** (mutation-2/triggers half 1, "Latent, not fixed"): "the first time [A] or
  [one or more B] ... each turn" wraps the `AnyOf` whole, so its batched alternative never triggers (CR 603.2c). No
  card. Open. **Fixed (triggers-fixes, Dec 4, see "Done by triggers-fixes").**
- **GI14. C5's referenced-records case** (mutation-2/trigger_timing.rs, compiler fix C5): a damage text whose
  pronoun records are referred to keeps them among the instructions `join_instructions` reads, so "deals A and B"
  sentences of such a text can still be split into two damage events (or separate sentences merged), against CR
  608.2c. No card found. Open. **Fixed (gaps-fixes-4, Dec 3, `89c9d9d`).**
- **GI15. triggers.rs L4** (mutation-2/triggers half 1): `trigger_in_range`'s exemption for combat conditions
  (`range-combat-trigger-events`) covers only bare `Attacks`, `Blocks`, `BecomesBlocked` and
  `BlocksOrBecomesBlocked`, not wrapped ones ("attacks alone", "enters or attacks"), so under limited range of
  influence (CR 801.7) those are range-checked as ordinary events. Open. **Fixed:** the wrapped ones by mutation-2
  half 2's D1/D2 (`c78e743`), alternatives of another kind ("enters or attacks", M4) by triggers-fixes (Dec 4).
- **GI16. simultaneous.rs L1–L4, L6, L7** (mutation-2/simultaneous, "Not engine bugs, or not fixed"; no card reaches
  them): a part's "that many" detected by a change of value (L1, L2); two parts planning the same damage counting both
  events (L3); the planned `Exile` skipping checks `Game::exec`'s makes (L4); a mixed instruction's first process
  sharing the single actions' batch (L6); "dealt damage this way" and "excess damage" not combined across players
  (L7). Open. **L4, L6 and L7 fixed (gaps-fixes-4, Dec 3):** L4 `820a5ea`, L6 `bde951a`, L7 `c812305`; L1-L3
  open (see "Left for gaps-fixes-5" below). **L1-L3 fixed (gaps-fixes-5, Dec 4, `a4046c62`).**
- **GI17. replacement.rs latent, no card** (mutation-2/replacement, batch 4): `with_hypothetical_entry` keeps the
  counters the object had in its previous zone (CR 122.2, 400.7); the hypothetical face-down permanent's
  characteristics as a layer 4–7 effect rather than layer 1b; keyword counters' timestamps in the hypothetical
  permanent; and the replacement step bound (4,097 effects on one event, against CR 616.1f). Open.
  **First part fixed (gaps-fixes-2, Dec 3, `0dd088e`):** the hypothetical permanent has only the counters it enters
  with (or keeps them under `counters_remain`); test `tests/cr/r614_012_audit_as_it_would_exist.rs`
  (`a_card_entering_from_a_graveyard_doesnt_bring_its_counters_to_how_it_would_exist`). The other three stay open.
  **Keyword counters' timestamps and the face-down characteristics fixed (gaps-fixes-5, Dec 4, `a4046c62`)**; the step
  bound stays the registered deviation `replacement-chain-step-bound`.
- **GI18. replacement audit: entry effects matched as zone changes to the battlefield see the card where it is**
  (engine-audit-1/replacement's "Remaining"), not as it would exist on the battlefield (CR 614.12). No card found.
  Open. **Fixed (gaps-fixes-4, Dec 3, `5825c36`)**: Land Equilibrium with a modal double-faced card's land face.
- **GI19. sba-copy audit** ("Remaining", Nov 12; no realistic case found): state-based actions performed before the
  check's zone changes (dungeon completion, daybound, space sculptor, battle protectors, speed, archenemy,
  planechase) could change last known information (CR 704.3: "... then performs all applicable state-based actions
  simultaneously as a single event."); destroy replacements run before the check's moves. Open (also in
  register-sweep-2's hand-over above). Not gaps, by register-sweep-2: legends with several names grouped transitively
  was the registered reading `legend-rule-groups-shared-names-transitively` (by name since Dec 23, decided by the
  user); a copy of a spell keeping
  the zone the original was cast from is no difference (every reader checks that it was cast).
  **Fixed (gaps-fixes-4, Dec 3, `d174783`)**, except battle protectors (by rulings); see "Done by gaps-fixes-4".
- **GI20. combat audit** ("Remaining", Nov 13): CR 510.4 for an existing creature gaining first strike after the
  first-strike step (no card; also in register-sweep-2's hand-over above). **Fixed (gaps-fixes-2, Dec 3,
  `83d489d`):** every permanent with first or double strike as the first step begins is recorded, in combat or not
  (and in the damage property); test `tests/cr/r510_audit_damage.rs`
  (`a_creature_with_first_strike_joining_combat_after_the_first_step_assigns_no_damage`). The requirement-search budget for
  boards of many different creatures is the registered `requirement-search-budget` (provisional).
- **GI21. ruling-conflicts-12's "Remaining"**, settled by register-sweep-2 as readings, not gaps: the player orders
  permanents entering together, not single effects, and is asked only when the order can matter (the user's decided
  `simultaneous-entries-ordered-by-controller` covers both); the order across permanents whose would-be controller an
  effect changes is the registered `entry-order-chosen-before-control-changes` (decided by the user, Dec 23: the
  player they now enter under, user-decisions-dec23-a); Stalwart Successor's is
  wording only (round trip). Its "Noticed" (delayed triggers not stamped for `first-time-is-about-the-trigger-event`,
  no card) is a gap: in register-sweep-2's hand-over above.
- **GI22. ruling-research-1's "Remaining"**: reflexive, delayed and state triggers start their "for as long as"
  period as they're put on the stack (their trigger time isn't recorded); conditions about other objects are checked
  at recomputations only; a copy's conditions about a new target are first checked with the original's targets;
  Grand Melee's simultaneous turns keep separate event lists (also in register-sweep-2's hand-over above). Open.
  **Copies and Grand Melee fixed (gaps-fixes-4, Dec 3, `e031273`, `afe3db8`)**; the trigger time (triggers.rs) and
  the recomputation-point check left, see "Left for gaps-fixes-5". **Trigger time fixed (triggers-fixes, Dec 4).**
- **GI23. Two `OfChosen` values in one effect share one choice** (user-decisions-nov10's remaining gap; also in
  register-sweep-2's hand-over above). No card. **Fixed (gaps-fixes-4, Dec 3, `59b3b1e`)**, with the wider form
  gaps-fixes-3 found (below).
- **Not swept here, found by register-sweep-2** (its hand-over above, landed the same day): North Star's permission
  can't pay a Phyrexian mana symbol with mana of another color (North Star is verified; CR 107.4f, 609.4b); a
  per-player required target that must differ from another required target (ruling-conflicts-7's "Remaining gaps",
  no card); delayed triggers not stamped (ruling-conflicts-12's "Noticed", no card). Open. (North Star: fixed by
  gaps-fixes-1. The per-player required target: fixed by gaps-fixes-4, `cc30e34`. The stamps: fixed by
  triggers-fixes, Dec 4.)
- **Found by judge-audit-2** (landed the same day), each with its fix item: `if-you-do-replaced-action` ("Each player
  who does" after a move a replacement effect sent elsewhere: CR 118.12 counts the player who started the action,
  the engine and its test don't; **done, user-decisions-dec23-a, Dec 23**); `loop-watch-determinism` (the fragmented-loop watch's game-state hashes hold
  process-wide counters, so two runs of one game differ); and the user's call `ruling-conflicts-14` (Divergent
  Transformations' rulings against CR 608.2e). Open.

### Left for a gaps-fixes-1 item (gaps-inventory, Dec 2)

In this order (supported cards first; each needs a regression test citing its rule or ruling):
0. North Star and Phyrexian mana symbols (verified; register-sweep-2's hand-over above).
1. GI06's leftover: Teferi, Temporal Pilgrim's "Then they shuffle each nonland permanent they control into its
   owner's library" (compiled), shuffled by each owner rather than by the target opponent (the Omen case is fixed).
2. GI09 Sacred Boon's one delayed trigger (compiled), GI07 Tempt with Bunnies' per-player part (compiled), GI08 token
   copies of several objects (re-check first).
3. GI10 Kathril's hexproof-variant counters, GI11 Henzie's blitz on a modal double-faced card's back face, GI12
   Tolarian Contempt's top-or-bottom announcement (each "not a small fix" by its rulings item).
4. The latent ones with no card: GI13 (C1's `FirstTimeEachTurn` form), GI14 (C5's referenced records), GI15 (L4),
   GI16 (simultaneous.rs L1–L4, L6, L7), GI17 (replacement.rs batch 4), GI18–GI20, GI22, GI23, permissions.rs' two
   (register-sweep-2 counts them as gaps: under "Readings" below), and register-sweep-2's per-player required target
   and delayed-trigger stamps.
5. The cleanup list below, after the triggers.rs half-2 mutation run (deleting code in triggers.rs now would move the
   mutants that run is measuring).

Done by gaps-fixes-1 (Dec 2): steps 0–3 (North Star `8fef869`, GI06's leftover `e33fb2f`, GI09 `7c2a8dc`, GI07
and GI08 `a79e9cc`, GI10 `42338b8`, GI11 `701176b`, GI12 `199697d`; marked on the entries above). Its review
(`4882f11`, `73dc382`): GI08's adders over every kind, GI10's "hexproof from each color", North Star's announced
way, and on GI12's card Tolarian Contempt each owner's choice and the feed's order of cards put into one library
position (marked on the entries above).

### Left for gaps-fixes-2 (gaps-fixes-1, Dec 2)

1. Step 4 above, none of it done by gaps-fixes-1 (time went to steps 0–3): GI13 (C1's `FirstTimeEachTurn` form), GI14
   (C5's referenced records), GI15 (triggers.rs L4), GI16 (simultaneous.rs L1–L4, L6, L7), GI17 (replacement.rs batch 4),
   GI18–GI20, GI22, GI23 (every `OfChosen` value is compiled with the one store `vars::CHOSEN_FOR_VALUE`, so two in one
   effect share a choice: `oracle/patterns/value_grammar.rs`), permissions.rs' two, register-sweep-2's per-player
   required target (`stack::required_slots` leaves `per_player` slots out of `distinct_slots_possible`) and delayed-
   trigger stamps (`Game::delayed_pending` doesn't call `seen_as_triggered`). GI13, GI15 and the stamps are in
   triggers.rs: wait for the triggers.rs half-2 mutation run, as for step 5.
2. Found by gaps-fixes-1: Indominus Rex, Alpha's "It enters with a flying counter on it if a card discarded this way has
   flying. The same is true for ... hexproof ..." gives one hexproof counter for any hexproof variant (Kathril's ruling
   on variants applies by analogy; Indominus Rex's rulings, 2023-11-10, say only "one of each kind of counter"): the
   variant counters exist now (GI10), its "enters with" replacement doesn't use them. A reading by analogy, so it needs
   a register entry (provisional: no ruling of Indominus Rex's speaks of variants). Repro (review): discarding Knight of
   Grace (hexproof from black) and Gladecover Scout (hexproof) gives a first strike and a hexproof counter (two cards
   drawn); by Kathril's ruling, a hexproof counter and a hexproof from black counter too (three).
   **Fixed (gaps-fixes-2, Dec 3, `2574319`):** a counter of each hexproof variant the discarded cards have
   (`keyword_repetition::variant_entry_counters`, `kw/keyword_variant_counters.rs`); register
   `keyword-counter-of-each-variant` (provisional); test `tests/rulings/kathril_hexproof_variants.rs`
   (`indominus_rex_enters_with_a_counter_of_each_hexproof_variant_discarded`).
3. Found by gaps-fixes-1: a permission to spend mana as though it were mana of any type (North Star, `pay_with_any_mana`)
   turns a colored symbol into generic mana, so "For each {B} in a cost, you may pay 2 life rather than pay that mana"
   (K'rrik, Son of Yawgmoth) no longer applies to that symbol, though CR 609.4b says the permission "doesn't change
   that cost". No test covers the pair. Not caused by gaps-fixes-1 (its review checked: the colored-to-generic
   conversion is older than `PhyrexianAny`). Repro: K'rrik, North Star's permission used for Doom Blade with one
   Mountain: the cast fails, though the Mountain pays {1} and 2 life could pay {B}.
   **Fixed (gaps-fixes-2, Dec 3, `7665c81`):** such a symbol becomes `ManaSymbol::AnyType` (one mana of any type, or
   the life the payer may pay for one of its colors) when the payer has a life payment for one of its colors
   (`ManaSymbol::paid_with_any_mana_by`; North Star, `pay_with_any_mana`, the activation permission); test
   `tests/cards/m_north_star.rs` (`krrik_still_lets_life_pay_a_black_symbol_mana_of_any_type_may_pay`); register
   `one-spell-spend-permission` notes it. The review (`fde33e9`) found the same conversion on the path the item
   missed, "You may spend mana as though it were mana of any color" for every cost (Chromatic Orrery, Mycosynth
   Lattice: `as_though::payment_cost`; repro: K'rrik, a tapped Chromatic Orrery, Doom Blade and one Mountain: not
   castable), fixed the same way, and added tests for it and for "mana of any type" to cast creature spells
   (Vizier of the Menagerie): `tests/rulings/gap_mana_payment.rs`
   (`krrik_life_still_pays_black_symbols_mana_of_any_color_may_pay`, `..._of_any_type_may_pay`). North Star's part
   moved with its compiled form (compile-manual-casting-costs, Dec 3) to `cast_rules::any_type_for` in the merge.
4. Step 5 (the cleanup list below), after the triggers.rs half-2 mutation run.
5. Found by gaps-fixes-1's review: a create instruction naming several kinds of tokens ("Create a 1/1 green Snake
   creature token, a 2/2 green Wolf creature token, and a 3/3 green Elephant creature token.", Bestial Menace)
   compiles to one `CreateToken` each, so the kinds are separate creations that enter one after another (with
   Peregrin Took, three Foods); one instruction's tokens are one creation under the decided
   `for-each-tokens-counters-life-one-event`, and they enter at the same time (CR 608.2f). Needs the instruction
   compiled as one creation of several kinds (`create_tokens_together`, as Clone Legion's copies are since GI08).
   **Fixed (gaps-fixes-2, Dec 3, `705ab06`):** a sequence made only of plain creations for one player (the shape
   `trigger_timing::creates_tokens_together` already took for one instruction) is performed as one creation of those
   kinds (`for_each_events::create_kinds_together`); register `for-each-tokens-counters-life-one-event` extended by
   analogy; test `tests/rulings/for_each_one_event.rs` (`bestial_menaces_three_kinds_of_tokens_are_one_creation`).
   The implementer told Frost Fair Lure Fish's two "create"s ("create two 1/1 blue Fish creature tokens and create
   two tapped Treasure tokens", the same compiled shape) apart by their parts' tapped status (`bb2c74b`); the review
   (`fde33e9`) replaced that with the compiler's distinction: the second "create" of a sentence keeps a sequence of
   its own (`oracle::effects::parse_clause`), so two instructions are two creations and two batches of entering
   tokens (before, the engine made them two creations in one batch); register
   `create-verbs-of-one-sentence-separate-instructions` (provisional); test
   `each_create_of_a_sentence_is_a_creation_of_its_own` (two custom cards, both untapped).
   Not covered: such an instruction compiled with another instruction in the same sequence (none of the ~20 cards
   with several kinds in one instruction found by a text search is), a part that's attacking, attached or a copy
   (The Companion of the Wilds' Royal role), and parts for different players.

Done by gaps-fixes-2 (Dec 3): points 2, 3 and 5 above (Indominus Rex `2574319`, K'rrik `7665c81`, several kinds of
tokens `705ab06`); of the gaps other items found: Wonderscape Sage's order (`07dd893`), several Squirrel-Whackers'
exchange order (`f6594c8`, CR 616.1), Liesa's tax as that many payments of 2 life (`655f19e`: Ashiok, Wicked
Manipulator and Font of Agonies see each payment; register `commander-tax-in-life-separate-payments`, provisional
then; since Dec 24 it's one payment of the total, by the user's decision, `commander-tax-in-life-one-payment`;
the review, `fde33e9`, made the payability check pay them in turn: each payment had been checked against the whole
life total, so at 3 life with two payments due she was offered and the cast then failed),
the loop fingerprint's effects by object and its command zone,
monarch and initiative (`78cc78a`), the properties' (object, ability) sets (`53d8f6a`), Show and Tell's Aura offer
(`7a5f9a3`; register `unenterable-aura-not-chosen`, provisional); of the latent ones GI20 (`83d489d`) and GI17's
counters (`0dd088e`).

### Left for gaps-fixes-3 (gaps-fixes-2, Dec 3)

1. Lifeline when every creature dies at once (compile-manual-grammar): the trigger-time check of an intervening "if"
   about the game state is made after the event (CR 603.10a, 603.4; Lifeline's ruling of 2010-03-01 has it trigger
   and do nothing on resolution, so a creature put onto the battlefield in response would make it return them). The
   check is in triggers.rs (`detect_triggers`), which waits for the triggers.rs half-2 mutation run. **Fixed
   (triggers-fixes, Dec 4).**
2. Player-level "can't be attacked" as a GameRule (compile-manual-rule-statics): no in-scope card's behavior differs.
   Island Sanctuary's "you can't be attacked except by creatures with flying and/or islandwalk" is compiled as
   "creatures without flying or islandwalk can't attack you", which allows and forbids the same attacks; its round
   trip fails on the renderer (its draw-step replacement shape is not worded), a renderer item. Personal Decoy is
   legal in no format (docs/DEFERRED.md).
3. Rules created by a resolved effect render only for "you" (compile-manual-rule-statics): every resolved-rule
   pattern (`oracle/patterns/game_rules_effects.rs`) produces `PlayerRef::You`, so no compiled card reaches the gap;
   rendering another player needs the rule's "you" phrases reworded for that player. Do it with the first pattern
   that produces one.
4. The loop fingerprint's remaining ids: object ids inside an effect's modifications and in mana, and the fresh links
   of gained abilities (loop-watch-determinism's "Left"); such loops run to the action limit
   (`growing-loops-run-to-the-limit`).
5. The latent ones with no card: GI13, GI15 and the delayed-trigger stamps (triggers.rs, after its half-2 mutation
   run); GI14; GI16 (simultaneous.rs L1–L4, L6, L7); GI17's other three parts; GI18; GI19; GI22; GI23 (two `OfChosen`
   values in one effect share `vars::CHOSEN_FOR_VALUE`: a distinct store per value needs an allocation per ability
   that keeps compiled ASTs the same from run to run; the parse of a pattern can be tried and dropped, so a counter
   on the `Builder` would number the stores by the attempts); permissions.rs' two; the per-player required target
   (`stack::required_slots` leaves `per_player` slots out of `distinct_slots_possible`: each player's part needs to
   be a slot of its own with candidates that player's).
6. The cleanup list below, after the triggers.rs half-2 mutation run.
7. Krenko's Buzzcrusher's per-object search process (ruling-conflicts-14): held for the user. gaps-fixes-2 changed it
   to one land's process (search, put, shuffle) after another, as `processes-of-several-players-one-after-another`
   (provisional) reads a process performed for each object (`fc5cf6c`), and reverted that (`9f3d298`): the user's
   decided `choices-for-each-player-made-in-turn` (Nov 19) names Krenko's Buzzcrusher, one search for a player's
   several lands (CR 701.23h), the cards found moving together and the library shuffled once, and its tests pin it
   (`tests/cr/r701_023h_one_search_for_each_object.rs`,
   `tests/cr/r701_023i_each_player_searches_then_cards_move.rs`). The two entries conflict for this card; the user
   decides which applies.
8. Found by gaps-fixes-2's review: a permission to spend mana as though it were mana of any type or color for one spell
   (North Star, "mana of any type can be spent to cast that spell" permissions, `pay_with_any_mana`) turns each colored
   symbol the payer can't pay with life into generic mana, though CR 609.4b says the permission "doesn't change that
   cost": what pays only generic mana can then pay it. Repro (review probe): North Star's permission used for Treasure
   Cruise ({7}{U}, delve) with no mana and eight cards in the graveyard: cast by exiling all eight, the {U} paid by
   delve (CR 702.66a: delve pays generic mana only); improvise likewise, and convoke (CR 702.51a: a colored symbol is
   paid by a creature of that color) treats such a symbol, and `ManaSymbol::PhyrexianAny` and `ManaSymbol::AnyType`,
   as generic. Older than gaps-fixes-1 and -2. A fix: always make such a symbol `ManaSymbol::AnyType` (one mana of any
   type), never generic, and have convoke pay it only with a creature of one of its colors.
   **Fixed (gaps-fixes-3, Dec 3, `372d6c2`):** every colored or hybrid symbol mana of any type may pay becomes
   `ManaSymbol::AnyType` (keeping its colors), {C} the new `ManaSymbol::AnyTypeColorless`, never generic mana: delve and
   improvise can't pay them, convoke pays a colored one only with a creature of one of its colors (an unpaid one stays
   in the cost rather than turning generic). Test `tests/cr/r609_004b_spend_permission_keeps_the_cost.rs` (North Star
   with Treasure Cruise, Reverse Engineer and Stoke the Flames). Also (`c9d713c`): a cost's {C} that mana of any type
   may pay still counts as {C} for "Spend this mana only to ... pay a cost that contains {C}" (Cultivator Drone). And
   (gaps-fixes-3's review, `89f55c6`): such a symbol (or a Phyrexian one) whose payer chose to pay it with mana
   rather than life (K'rrik, Son of Yawgmoth's, or 2 life) still became generic mana (`choose_payment_ways_for`): it
   stays `ManaSymbol::AnyType` (test: K'rrik, North Star and Murderous Cut, delve paying only the {4}).

Also fixed by gaps-fixes-3 (from its brief, Dec 3):
- turn.rs mutation-sample leftovers (`7c772b3`): a departed player's "last turn" information can't be found once
  their next turn after leaving would have begun (CR 800.4i). register-sweep-3 landed the same fix first (`2886e0c`,
  `DepartedPlayer::next_turn_would_have_begun`, `history_query::last_turn_findable`); merging it, gaps-fixes-3 kept
  that mechanism, dropped its own `Player` field, and added "last combat" (`HistoryWindow::PlayersLastCombat`, no card
  reaches it) and the Grand Melee path below; its test (`tests/cr/r800_004i_a_departed_players_last_turn.rs`, Avenge,
  the player leaving during their own turn) stays beside register-sweep-3's (leaving during another's). Grand
  Melee: a marker passing over a departed player's seat begins their would-be turn then unless another marker within
  the three seats to their left would have made them wait (CR 807.4c-d, 800.4k-m; register
  `grand-melee-departed-turn-as-the-marker-passes`, provisional; test
  `tests/cr/r807_004c_a_departed_players_turn_passed_over.rs`), and (the review, `2ba18ce`) one that would have waited
  begins as soon as no other marker is within those seats, as the player four seats to their left takes it, rather
  than only as the marker's new holder begins (`TurnMarker::departed_waiting`); the 800.4m test in
  `tests/cr/r800_multiplayer_general.rs` uses Mass Diminish (with its ruling) instead of the digital-only Hag of Inner
  Weakness.
- compile-manual-casting-costs' leftover (`5420293`): "You may cast a spell with [keyword] from your hand. If you do,
  pay its [keyword] cost rather than its mana cost." compiles for suspend and for the alternative-cost keywords cast
  from the hand with no condition (evoke, overload, bestow, dash, awaken, mutate, cleave, blitz), the card cast that
  way so "if its [keyword] cost was paid" applies (CR 118.9, 608.2g, 702.74a; test
  `tests/cr/r118_009_cast_for_a_keyword_cost.rs`, one test for each keyword since the review; register
  `keyword-cost-instruction-casts-that-way`, added by the review, which also took emerge off the list: whether "its
  emerge cost" includes the creature sacrificed is open, CR 702.119a and 702.119c against the reminder text's "the
  emerge cost"). Only The Face of Boe prints the phrase.

### Left for gaps-fixes-4 (gaps-fixes-3, Dec 3)

1. Everything in triggers.rs (Lifeline, GI13, GI15, the delayed-trigger stamps, the cleanup list): after the
   triggers.rs half-2 mutation run.
2. Held for the user: Krenko's Buzzcrusher's per-object search process; Thieves' Auction; `if-you-do-replaced-action`.
3. GI23, wider than recorded: an `OfChosen` value ("the power of a creature you control") is chosen only by an
   instruction that defines X (`Effect::StoreValue`, `Effect::SetX`). The compiler also puts it inline ("Draw X cards,
   where X is the power of a creature you control. Then you gain X life, where X is the toughness of a creature you
   control." compiles each value into its instruction, and "the power of a creature you control plus the toughness of
   an artifact you control" two into one sum): those are never asked and take the first candidate, and every value
   shares `vars::CHOSEN_FOR_VALUE` (14_050 in the compiled AST). No printed card (Stinging Study's shape goes through
   `StoreValue`). A fix needs the choice made by whatever instruction evaluates the value (a walk of each executed
   effect is costly: `chosen_object_value::of_chosen` serializes it) and a store per value numbered by position in
   the ability (a post-pass over the compiled ability, since a `Builder` counter would count dropped parse attempts).
4. The per-player required target (`stack::required_slots` leaves `per_player` slots out of `distinct_slots_possible`):
   each player's part needs to be a slot of its own with that player's candidates, so `target_groups` sees them; no
   card has a per-player slot that must differ from another required one. Not reached.
5. The loop fingerprint's remaining ids (object ids inside effects and mana, fresh links of gained abilities;
   loop-watch-determinism's "Remaining gaps"): such loops run to the action limit (`growing-loops-run-to-the-limit`).
   Needs the fingerprint to rename object ids by a canonical order, as `rename_uids` does for ability ids. Not reached.
6. permissions.rs' two (a static permission's use identified only by its source, way 0; the mixed-group default of
   `choose_cast_permission`): no card; not reached.
7. GI14, GI16 (simultaneous.rs L1–L4, L6, L7), GI17's other three parts, GI18, GI19, GI22: no card; not reached.
8. Grand Melee's approximation left by `grand-melee-departed-turn-as-the-marker-passes`: a departed player's
   phased-out permanents phase in during the untap step of the next turn of the marker that passed over them, not
   the next untap step of any marker's turn (CR 702.26n: "the next untap step after that player's next turn would
   have begun"), which comes first when that marker's holder waits; `GameObject::phased_out_under` names one player
   whose untap step phases them in. Only Grand Melee games reach it.
9. Carried over from gaps-fixes-2's list, not in gaps-fixes-3's brief: its 2 (player-level "can't be attacked" as a
   `GameRule`: no in-scope card's behavior differs) and 3 (rules a resolved effect creates render only for "you": do
   it with the first pattern that produces another player).

### Done by gaps-fixes-4 (Dec 3)

From "Left for gaps-fixes-4" above (its points 3-9; points 1-2 weren't in the brief):

- **3. GI23, wider form** (`59b3b1e`): each `Value::OfChosen` ("the power of a creature you control") gets a store of
  its own, `vars::CHOSEN_FOR_VALUE + k` with `k` its position in the ability (16 stores; a pass over a face's compiled
  abilities, `chosen_object_value::number_and_hoist`, run by `oracle::compile`, so the numbering is the same from one
  compile to the next), and an instruction that holds such a value itself ("~ deals damage equal to the power of a
  creature you control to each opponent", "the power of ... plus the toughness of ...") gets the choice put before it
  (a `StoreValue` of the value under its own store), so it's asked as that instruction is applied. CR 608.2d: "If an
  effect of a spell or ability offers any choices other than choices already made as part of casting the spell,
  activating the ability, or otherwise putting the spell or ability on the stack, the player announces these while
  applying the effect." Register `of-chosen-values-chosen-separately` (new, provisional: an extension of the decided
  `a-commander-you-own-is-chosen` to several values; Stinging Study's two rulings, both 2021-04-16, are its only
  rulings and speak of one value). Test `tests/cr/r608_002d_each_chosen_value_its_own_choice.rs` (custom cards; the
  renderer words the hoisted choice as the "where X is" it amounts to). A scan of the whole pool's compiled abilities
  found one `OfChosen` value (Stinging Study's, defined by "where X is"; its AST is unchanged). The review (Dec 3)
  found the pass put a choice in an instruction another holds before the whole of it: in "For each opponent, ~ deals
  damage to that player equal to the power of a creature that player controls." the choice was asked before the
  parts, where "that player" is no one (no candidate, so never asked: the first creature taken), and in "You may
  have ~ deal damage equal to the power of a creature you control ..." before the player decided. Now the fields
  of such instructions (`chosen_object_value::nested_instructions`: each player's or object's part, "you may", a
  payment's branches, a repetition, a delayed instruction) are instruction positions of their own (CR 608.2d,
  608.2e; tests `each_players_part_chooses_among_that_players_objects`,
  `a_value_in_what_a_player_may_do_is_chosen_only_if_they_do_it`).
- **4. The per-player required target** (`cc30e34`): each player's required targets of a per-player slot are a part
  of their own, with that player's candidates, in the search for different targets "another target" requires
  (`stack::required_parts`, `target_groups::distinct_parts_possible`), and a per-player slot's choices aren't offered
  a target that would leave a later required instance without one (`per_player_targets::choose`'s `keeps`). CR 115.3:
  "The same target can't be chosen multiple times for any one instance of the word “target” on a spell or ability.
  If the spell or ability uses the word “target” in multiple places, the same object or player can be chosen once
  for each instance of the word “target” (as long as it fits the targeting criteria). ..."; CR 601.2c. Register
  `per-player-required-targets` (decided) cited. Test `tests/cr/r115_003_another_target_for_each_player.rs` (custom
  cards "Destroy target creature. For each opponent, destroy another target creature that player controls." and the
  per-player instance first).
- **6. permissions.rs' two:** (a) a static permission's use (`dc7b6b3`) records the link of the static ability that
  gives it (`PermissionUse::link`, `CastPermission::link`), and a static permission and its "When you cast ... this
  way" rider of the same block share a link (`oracle::patterns::played_this_way::link_riders`, `PERMISSION_LINK` +
  the block's index, or the permission's own link if it has one), so the rider doesn't trigger for a spell cast with
  another static permission of the same source. CR 607.2h: "If an object has both a static ability and one or more
  triggered abilities printed on it in the same paragraph, each of those triggered abilities is linked to the static
  ability. Each triggered ability refers only to actions taken as a result of the static ability." (the
  implementer's CR 400.7h is about other parts of an effect finding the spell; the review cited 607.2h and 603.11).
  Test `tests/cr/r601_003_played_this_way_other_permissions.rs`
  (`a_static_permissions_rider_ignores_another_static_permission_of_the_same_source`, a custom card). Galea, Kindler
  of Hope is the only printed card with such a rider (a scan of the pool's compiled abilities: the only face the
  pass changes; its four rulings, all 2021-07-23, are about looking at the top card and costs). No register entry:
  CR 607.2h settles the reading; no ambiguity found. The review added a guard: a permission or rider that reads
  what's kept under link 0 (cards linked to the source, a chosen value) keeps link 0, which a new link would lose. (b)
  `choose_cast_permission`'s mixed-group default: already as its doc says since
  user-decisions-nov20b (`40e41e0`, register `permission-choice-always-asked`, decided: "Default (no answer or an
  invalid one): the card's own permission if its costs could be paid, otherwise the first permission whose costs
  could be paid"); MUTATION.md's note predates it. Nothing to fix.
- **7. GI16 L4** (`820a5ea`): the planned exile of an "each player" instruction finds what an earlier part of the
  effect moved (CR 400.7j: "If an effect causes an object to move to a public zone, other parts of that effect can
  find that object. ..."), leaves out what the spell or ability can't cause its player to exile (The Master,
  Multiplied: "Triggered abilities you control can't cause you to sacrifice or exile creature tokens you control.";
  its ruling of 2023-10-13 calls myriad's exile "a triggered ability"), and records the face-down cards looked at,
  the source moved and the cards dug, as `Game::exec`'s `Exile` does. Test
  `tests/rulings/sacrifice_causes_each_player_exile.rs` (before: P0's own Soldier token exiled). **GI16 L7**
  (`c812305`): after an "each player" damage instruction, the objects and players dealt damage this way and the
  excess damage are every part's together (`Frames::finish`, as "it" and the cards drawn already were; CR 608.2c),
  and within a part its excess damage is its own recipients' (`record`; CR 120.10: "... If those sources together
  dealt an amount of damage to a creature greater than lethal damage, excess damage equal to the difference was dealt
  to that creature. ..."). Test `tests/cr/r608_002f_each_players_damage_this_way.rs` (hand-built bodies: no compiled
  text reads them after a per-player damage instruction).
- **5. The loop fingerprint's remaining ids** (`85b3873`): object ids inside an effect's modifications and in mana
  pools are fingerprinted as the objects they name are (`Game::loop_canon_ids`, the objects' loop keys), and links
  effects hand out (from 0x8000 on, abilities gained anew, CR 607.5: "If an object acquires a pair of linked abilities
  as part of the same effect, the abilities will be similarly linked to one another on that object even though they
  weren't printed on that object. ...") renamed in order of appearance. CR 400.7: "An object that moves from one zone
  to another becomes a new object with no memory of, or relation to, its previous existence." Register
  `mandatory-loop-detection` (decided) updated. Unit test `game_end::tests::
  the_loop_fingerprint_names_the_objects_in_an_effect_by_what_they_are` (a Devourer loop gaining "all activated
  abilities of that card" was tried as an integration test and was recognized as a loop before the fix too: its
  effect's modifications name no object id).
- **8. Grand Melee's phase-in** (`1d81f86`): once a departed player's next turn would have begun, what phased out
  under their control phases in during the next untap step, whoever's turn it begins (`kw::phasing::untap_step`,
  `departed_turn_begun`), not during the passing marker's holder's, who may wait. CR 702.26n: "... If a phased-out
  permanent phased out under the control of a player who has left the game, that permanent phases in during the
  next untap step after that player's next turn would have begun."; CR 807.4d: "A player who receives a turn marker
  can't begin their turn if any player in the three seats to their left has a turn marker. If this is the case, that
  player waits until the player four seats to their left takes the other turn marker." Register
  `grand-melee-departed-turn-as-the-marker-passes` (provisional): the approximation removed. Test
  `tests/cr/r807_004c_a_departed_players_turn_passed_over.rs`
  (`a_departed_players_phased_out_permanent_phases_in_at_the_next_untap_step_of_any_marker`).

Second round (the coordinator's request, Dec 3: the brief's steps 3 and 6 in full):

- **GI14** (`89c9d9d`): the group a later sentence's "those creatures" refers to (`pronoun_groups::place_store`) is
  recorded before a one-"deals" damage instruction ("~ deals 2 damage to each opponent and 1 damage to each creature
  your opponents control. Tap those creatures."), not between its parts, which split it into two damage events. CR
  608.2c; CR 603.2c: "An ability triggers only once each time its trigger event occurs. However, it can trigger
  repeatedly if one event contains multiple occurrences."; Blaze Commando's ruling (the number of times the word
  "deals" appears). The search records (`INTRODUCED`) sit in the search's own sequence and never split a damage
  instruction; separate sentences are performed one by one whatever the join builds, so the "merged" variant doesn't
  arise. No printed card has the shape (text search). Test `tests/rulings/r_p165_burn.rs`
  (`blaze_commando_counts_one_deals_whose_group_a_later_sentence_refers_to`, a custom sorcery).
- **GI16 L6** (`bde951a`): the first process of an "each player" instruction mixing processes and single actions is
  a batch of its own after the simultaneous actions (CR 608.2f, 603.2c). Test
  `tests/cr/r608_002f_mixed_instruction_batches.rs` (hand-built body: P1's two-step part and P0's single token
  creation; "Whenever one or more creatures enter" triggers twice).
- **GI18** (`5825c36`): a replacement of a move to the battlefield whose event names characteristics checks the
  permanent as it would exist there (`ReplacementEvent::ZoneChange` with `matches_entering`): Land Equilibrium sees
  Valakut Awakening played as Valakut Stoneforge as a land. CR 614.12 (quoted in the register), 712.8a ("While a
  double-faced card is outside the game or in a zone other than the battlefield or stack, it has only the
  characteristics of its front face."), 712.12. Register `zone-change-to-battlefield-as-it-would-exist` (new,
  provisional; Land Equilibrium's three rulings of 2009-10-01 and Containment Priest's of 2021-03-19 quoted). Test
  `tests/cards/c5_mana_replacements.rs` (`land_equilibrium_sees_a_modal_double_faced_card_played_as_its_land_face`).
- **GI19** (`d174783`): CR 704.3 ("... then performs all applicable state-based actions simultaneously as a single
  event."): the state-based actions the check performed before its zone changes now happen after them, so a
  permanent leaving in the check keeps its last known information from before them: a player's speed starting
  (704.5aa: "If a player controls a permanent with start your engines! and that player has no speed, that player's
  speed becomes 1."), a regeneration replacing a destruction (701.19a, `ZoneState::regenerated_instead`,
  `Game::regenerate_now`; the destructions' other replacement events too), space sculptor's sector designations
  (704.5u) and planeswalking away from a phenomenon (704.6f: "In a Planechase game, if a phenomenon card is face up in
  the command zone, and it isn't the source of a triggered ability that has triggered but not yet left the stack,
  the planar controller planeswalks."). Tests `tests/cr/r704_003_sba_single_event_lki.rs` (speed, regeneration),
  `tests/keywords/k702_158_space_sculptor.rs` (`a_creature_dying_in_the_check_isnt_given_a_sector`),
  `tests/cr/r704_variant_sbas.rs` (`a_creature_dying_as_the_phenomenon_is_left_has_its_power_from_before`, Krosa).
  Not changed: battle protectors (704.5x-y) are still chosen first, as Invasion of Theros's and Invasion of Segovia's
  rulings have the controller choose one for a Siege copy put into the graveyard in the same check (tried and
  reverted: `a_siege_that_never_had_defense_counters_goes_to_the_graveyard_without_triggering` failed); dungeon
  completion (704.5t) changes no permanent; daybound and nightbound transforming isn't a state-based action (CR
  702.145c: "This happens immediately and isn't a state-based action."). The review (Dec 3): the sector change had
  the designations chosen after the zone changes, so a creature leaving in the check was never chosen for (and the
  test pinned that); 704.5u applies to it as the check begins, and as the Sieges' rulings have a protector chosen for
  a battle leaving in the same check, the choices are now made as the check begins and the designations given after
  the zone changes (`kw/space_sculptor.rs`, `KeywordState::pending_sectors`); the test checks the dying creature's
  last known information (CR 704.8).
- **GI22**, copies (`e031273`): a copy's "for as long as" period, and the check of its conditions about other objects,
  start again once new targets are chosen for it (CR 707.10c: "Once the player has decided what the copy's targets
  will be, the copy is put onto the stack with those targets."; `duration_windows::copy_targets_chosen`). Register
  `copied-ability-duration-starts-as-the-copy-is-created` (decided): its recorded limitation lifted. Test
  `a_copy_with_a_new_target_has_its_period_start_with_that_target` (Old Man of the Sea and Lithoform Engine).
  **Grand Melee** (`afe3db8`): switching turns notes on the abilities waiting on the other turns' stacks what the
  outgoing turn did to their sources (`duration_windows::note_while_away`, `Window::away`), so a source untapped
  during another marker's turn ends the waiting period (CR 611.2b). Register
  `for-as-long-as-checked-continually-from-activation` (decided) cited. Test
  `a_source_untapped_during_another_grand_melee_turn_ends_the_waiting_period`. The review (Dec 3) found the position
  the outgoing turn's events were counted from (`GrandMelee::entered_at`) kept when that marker's next turn began
  (`Game::begin_turn` sets the turn's events aside) or the marker was removed, so a change early in the next turn
  went unseen and the outgoing turn's last events weren't noted: now noted before the events are set aside and
  counted from the new turn's first (`grand_melee::note_for_waiting`; unit test
  `a_source_changed_early_in_another_markers_next_turn_ends_the_waiting_period`).
- **Step 6** (`f26d1dc`): `GameRule::PlayersCantBeAttacked { who, except }` ("You can't be attacked [except by
  creatures with ...]"), a restriction on the declaration of attackers (CR 508.1c: "The active player checks each
  creature they control to see whether it's affected by any restrictions (effects that say a creature can't attack,
  or that it can't attack unless some condition is met). If any restrictions are being disobeyed, the declaration of
  attackers is illegal."; not on creatures put onto the battlefield attacking, 508.4c), as a static ability and, for
  a duration, as a resolved effect for any player; Island Sanctuary's instruction now gives its controller the rule
  (it compiled as a creature restriction). `game_rule_effect` words a rule for a player other than "you" from its
  "you" wording ("Until your next turn, target player can't be attacked." renders as "Target player can't be
  attacked until your next turn."). Register `player-cant-be-attacked-at-declaration` (new, provisional; Personal
  Decoy's and Island Sanctuary's rulings quoted). Tests `tests/cr/r508_001c_players_cant_be_attacked.rs` (4 tests,
  custom cards, the render included), `tests/cards/c4_replacements.rs` (Island Sanctuary).

### Left for gaps-fixes-5 (gaps-fixes-4, Dec 3)

1. Everything in triggers.rs (Lifeline, GI13, GI15, the delayed-trigger stamps, the cleanup list) and GI22's first
   part (reflexive, delayed and state triggers start their "for as long as" period as they're put on the stack: their
   trigger time is recorded in triggers.rs): after the triggers.rs half-2 mutation run. **Done by triggers-fixes
   (Dec 4), see "Done by triggers-fixes".**
2. Held for the user: Krenko's Buzzcrusher's per-object search process; Thieves' Auction; `if-you-do-replaced-action`.
3. GI16 L1, L2 (a part's "that many" detected by a change of value): needs a "number was set" flag in `Ctx` (eval.rs,
   under a mutation run) or at each of the 36 places that set `ctx.prev_value`. L3 (two parts planning the same
   damage each count both events): which part a merged or prevented event counts for is a judgment call no rule or
   card settles.
4. GI17's other parts: the face-down characteristics as a layer 4-7 effect rather than layer 1b (the real entry, not
   only the hypothetical one, puts "with" characteristics in layers 4-7: a layers change); keyword counters'
   timestamps in the hypothetical permanent; the replacement step bound (registered deviation
   `replacement-chain-step-bound`, provisional: counting only steps that repeat an effect would make chains exact,
   but no test can show it in reasonable time, 4,098 effects on one event; tried and reverted).
5. GI22's recomputation-point check (conditions about other objects are checked as characteristics are computed, so
   a change and change back within one action without a recomputation would be missed): no engine action changes
   and restores such a condition without a recomputation between (each instruction recomputes first, and a single
   primitive changes one thing), so no test can show it; a check at each event would need characteristics
   recomputed in the middle of actions (`Game::recompute` timing, game.rs and layers.rs).
6. Found by the review (Dec 3), no card: two static permissions of one source told apart by their link
   (`played_this_way::link_riders`) only when the permission with the rider can take a new link; one whose permission
   or rider reads what's kept under link 0 (cards linked to the source, a chosen value) keeps link 0, so a second
   static permission of that source with link 0 would trigger its rider again (the use would need to record the
   permission ability itself, not a link).

### Done by gaps-fixes-5 (Dec 4)

From "Left for gaps-fixes-5" above (its points 3, 4 and 6; 1, 2 and 5 weren't in the brief):

- **3. GI16 L1, L2** (`a4046c62`): `Ctx::prev_value_set`, set by `Ctx::set_prev_value` at every place that sets an
  instruction's number (resolve.rs, simultaneous.rs's planned actions, the keyword and rule modules: 34 places; the field is private, so a new write must go through it), and
  cleared as each part of an "each player" instruction begins (`Frames::enter`); a part counts as setting "that many"
  ("the life lost this way") by the flag, not by a change of value, so a part setting it to the value it had (L1), or
  every part doing so (L2: the total was the number from before), counts. CR 608.2c: "... Don’t just apply effects
  step by step without thinking in these cases—read the whole text and apply the rules of English to the text."
  Tests `tests/cr/r608_002e_each_player_instruction_parts.rs` (`a_part_setting_the_number_to_the_value_it_had_counts`,
  `every_part_setting_the_number_to_the_value_it_had_counts`). An "each player" instruction no part of which sets the
  number (every part's condition failed) leaves it as it was, as `Effect::If` does for one player. A scan of the
  pool's compiled abilities (Dec 4) found six cards reading the number after an "each player" instruction (Debt to the
  Deathless, Blood Tribute, Shard of the Nightbringer, Spiteful Repossession, Truce, Temporary Truce), none with a
  number set before it: no printed card changes. **L3**: registered and fixed rather than registered as it was (each
  part counted the whole event, so the total counted shared damage once for each part, and so did a shared
  recipient's excess damage): the damage from one source to one recipient is one merged event
  (`deal_damage_batch`), and `simultaneous::claim_damage` shares it out, each part in APNAP order counting up to the
  damage it planned (an increase to the first, a prevention taken from the last), and a shared recipient's excess
  damage counts once (CR 120.10: "If those sources together dealt an amount of damage to a creature greater than
  lethal damage, excess damage equal to the difference was dealt to that creature."). Register
  `each-player-shared-damage-counted-once` (new, provisional; CR 608.2f, 608.2c, 120.4b, 120.10). Tests
  `tests/cr/r608_002f_each_players_damage_this_way.rs` (`damage_two_parts_deal_to_the_same_recipient_is_counted_once`,
  `each_part_counts_the_damage_it_dealt_to_a_shared_recipient`, `excess_damage_to_a_shared_recipient_is_counted_once`;
  hand-built bodies).
- **6. Two static permissions sharing link 0** (`a4046c62`): a static permission's use records the permission ability
  itself (`PermissionUse::ability`, its uid, carried in `ActiveStatics::play_permissions` and `CastPermission`), and a
  rider refers to it only if it's the permission printed in the rider's paragraph (`permissions::same_paragraph`: the
  abilities of one paragraph are compiled with its text, which grants and copies keep). CR 607.2h: "If an object has
  both a static ability and one or more triggered abilities printed on it in the same paragraph, each of those
  triggered abilities is linked to the static ability. Each triggered ability refers only to actions taken as a result
  of the static ability." Tests `tests/cr/r601_003_played_this_way_other_permissions.rs`
  (`a_static_permissions_rider_ignores_another_static_permission_with_the_same_link`, links forced to 0;
  `a_rider_reading_a_chosen_value_ignores_another_static_permission_of_the_source`, compiled with link 0). No printed
  card changes: Galea, Kindler of Hope, The Fourth Doctor ("When you do") and Share the Spoils ("When they do") have
  such riders, each with one permission sharing the rider's text.
- **4. GI17's other parts** (`a4046c62`): the hypothetical permanent (`Game::with_hypothetical_entry`) gives
  timestamps in `perform_move`'s order: its own, its "as this enters" effects, the effect saying what it "is" as it
  enters, the counters it enters with (each kind its own, so a keyword counter is later than that effect, register
  `entering-counters-after-what-the-effect-says-it-is`, new, provisional: CR 611.2e, 613.7b,
  "A continuous effect generated by the resolution of a spell or ability receives a timestamp at the time it’s
  created."; 613.7c, "Each counter receives a timestamp as it’s put on an object or player. ..."), then what "as this
  enters" replacements did. The characteristics listed for a permanent put onto the battlefield face down are a
  `Duration::WhileFaceDown` effect there too, so layer 1b (CR 708.2: "... Any listed characteristics are the copiable
  values of that object’s characteristics."; 613.2b), and the way it's put there face down is recorded as it enters,
  there and in the real entry (`EtbInfo::face_down_way`): a cloaked card had the plain face-down characteristics as
  it entered and got its ward {2} only afterwards (CR 701.58a: "To cloak a card, turn it face down. It becomes a 2/2
  face-down creature card with ward {2}, no name, no subtypes, and no mana cost. ..."), so "Creatures with ward
  enter tapped" missed it (found by the review). The real entry already
  applied listed face-down characteristics in layer 1b (`perform_move`'s `WhileFaceDown`, since Nov 20, applied by
  `apply_face_down_listed`): the note above that it puts them in layers 4-7 was about the hypothetical permanent only,
  so no layers change was needed. Tests `tests/cr/r614_012_hypothetical_entry_order.rs` (a flying counter with an
  effect that removes flying; a face-down 4/4 under a "base power and toughness 1/1" static; a disguised spell's ward,
  a regression test; Cryptic Coat's cloaked card, citing its ruling "It becomes a 2/2 face-down creature card with
  ward {2} and no name, mana cost, or creature types." (2024-02-02)). The replacement step bound stays the registered deviation `replacement-chain-step-bound`.

Left: GI22's recomputation-point check, the triggers.rs items (point 1) and the held ones (point 2), as the brief
says; nothing else of the list.

### Fixed since Nov 10 (marked here; details in the items)

- **GI24. The payment planner and repeatable mana abilities**: fixed by small-fixes-7 and small-fixes-8 (the entry
  "Residual: a repeatable mana ability is planned at most once per payment" above). What small-fixes-8 left (a chain
  of consumers in another order than `exec_key`'s, fixed by engine-fixes-dec23's review; an object tapped for one planned
  cost and sacrificed for a later
  one; the castable list's convoke and restricted-mana optimism, `castability-is-optimistic`): open, under that entry
  ("Add one mana of each of two different colors" planned as any colors, and per-object sources planned without the
  replacement effects and triggered mana abilities of tapping them: fixed by engine-fixes-dec23).
- **GI25. "At the beginning of the next turn's upkeep"** compiled like "the next upkeep" (57 cards, 40 verified:
  Heal, Portent, Urza's Bauble, ...): fixed by small-fixes-7 (a delayed trigger of its own;
  `tests/cr/r603_007b_next_turns_upkeep.rs`; register `next-turns-upkeep-is-the-next-turns-first`, provisional).
- **GI26. G32's copy-ordering bullet** (several spell copies stacked in a fixed order, CR 405.3): fixed;
  `tests/cr/r405_copies_order.rs`, `tests/cards/copies_ordered.rs`.
- **GI27. Helm of Obedience's process ending on a shuffled-back card** (decision-audit-1): fixed by small-fixes-3.
  The entering-permanents snapshot adding back a face-down source's effect (Grumgully under Ixidron with Rescuer
  Sphinx; decision-audit-1): fixed by user-decisions-nov20b (`tests/cr/r614_012_effects_of_a_permanent_that_leaves.rs`).
- **GI28. Omniscience with a card's own "flash if you pay {2} more"** (Rout; mutation-2/permissions) and **Myr
  Welder with two Unstable Amulets** (CR 607.5): fixed by small-fixes-5 (`tests/cr/r607_005_until_another_instances.rs`);
  the hashed links by gaps-residual-2.
- **GI29. Seat-symmetry games 175 and 405** (gaps-residual-2's "Found, not fixed"): fixed by small-fixes-6.
- **GI30. roundtrip-pairs-6's Rakdos, the Showstopper and Counterbalance**: fixed by that item.

Not a fix for now: Invoke the Firemind's X announced before its modes (docs/rulings-uncovered.tsv; CR 601.2b) is the
deviation `x-announced-before-modes`, which the user kept as documented (call 37, Nov 20, "Revisit later").
Out of scope or not settable up: Tenacious Pup (digital-only), Clown Car's and Attempted Murder's infinite X, Drop
Tower's Grand Marshal Macie, Lore Seeker's Agent of Acquisitions (docs/DEFERRED.md), Comet, Stellar Pup (no supported
card sets it up).

### Readings (for register-sweep-2, not registered here)

register-sweep-2 (landed the same day) settled the first six: L1 and L3 registered (provisional), the next two and
Q2 cited by decided entries, permissions.rs' two counted as latent gaps (no card). register-sweep-3 (Dec 3) registered
the last two: `shuffle-instead-shuffled-by-the-owner` and `entering-counter-addition-goes-to-the-controllers-part`
(both provisional then, both decided by the user on Dec 23: the replacement effect's "you" shuffles, and the creature's
controller chooses the part, which can change the total: with P1's Vorinclex doubling the tribute part, 5 counters where
the first part would get 4).

- triggers.rs L1: an attachment phasing out with its permanent sees it phase out (The War Doctor's ruling covers
  permanents phasing out together, not attachments; no pool Aura or Equipment has a phase-out trigger). Registered:
  `phase-out-look-back-includes-attachments`.
- triggers.rs L3: a battle entering under limited range of influence counts its controller as a party of the event,
  though CR 801.2d puts it in range through its protector. Registered: `entering-event-includes-its-controller-for-range`.
  **Switched by the user, Dec 23** (user-decisions-dec23-a): only the entering permanent must be in range.
- zones-lki audit: a phased-out source's characteristics aren't frozen as it phased out (recorded limitation of
  `phased-out-source-still-acts`, decided; on the "Revisit later" list). **Switched by the user, Dec 23**
  (user-decisions-dec23-c): the source's last known information, as it phased out.
- triggers audit: Jailbreak's reflexive "When that permanent enters" isn't caused by the ability
  (`ability-triggered-cause-is-the-event`, decided, recorded limitation).
- permissions.rs: a static permission's use identified only by its source (way 0); `choose_cast_permission`'s
  default for a group mixing the card's own way with effects' is option 0 (no card after small-fixes-5). Latent gaps
  (register-sweep-2).
- ruling-conflicts-12 Q2: an effect whose source an earlier-applied effect changes without leaving stops applying
  (616.1f; Ixidron turning Grumgully face down; Rhythm of the Wild's ruling speaks only of leaving). Covered by
  `simultaneous-entries-ordered-by-controller` (decided).
- gaps-inventory review: who shuffles for a replacement effect's "reveal ~ and shuffle it into its owner's library
  instead" (Darksteel Colossus, Blightsteel Colossus, Progenitus, Legacy Weapon, Nexus of Fate) when the effect's
  controller isn't the owner (a stolen Darksteel Colossus sacrificed or destroyed): the engine has the owner shuffle
  (`LibraryPosition::Shuffled` moves other than a resolving spell's), where
  `shuffle-into-owners-library-by-the-instructions-player` would have the effect's controller shuffle; no rule or
  ruling says who performs a replacement effect's modified event (614.6), and none of these cards' rulings names a
  shuffler. **Switched by the user, Dec 23** (user-decisions-dec23-b): the effect's controller, its "you", shuffles.
- gaps-inventory: where "that many plus one" (Hardened Scales) goes when several players put counters of one kind on
  an entering permanent (tribute) and an effect that depends on who puts them also applies (an opponent's Vorinclex,
  Monstrous Raider halving one part): the first part, its controller's (register
  `entering-counter-addition-goes-to-the-controllers-part`, provisional); with effects that add or double, every
  choice gives the same total. No rule or ruling covers it.
  **Switched by the user, Dec 23** (user-decisions-dec23-d): the permanent's controller chooses the part.

### Handed over by register-sweep-3 (Dec 3)

Work item register-sweep-3 read every "Remaining", "Left", "Not done", "Not pursued", "Noted", "deviation",
"approximation", "reading" and "equivalent" passage written since Dec 2 18:00 (report:
docs/agents/reports/register-sweep-3.md). It fixed the two plain bugs it found that were small (CR 800.4i: a departed
player's "last turn" was found after their next turn would have begun, Avenge, `2886e0c`, which also settles that part
of gaps-fixes-3's brief, step 2; CR 702.29c: Abandoned Sarcophagus's "it wasn't cycled" counted a discard for any
ability of the card, latent, `61f6753`) and the pool payment's disagreement with the payment planner under Celestial
Dawn (latent, `2886e0c`; register `only-as-colorless-before-other-spend-permissions`). Every other plain bug the
passages name was already on a list: gaps-fixes-2's brief (Lifeline, Wonderscape Sage, the loop fingerprint, Krenko's
Buzzcrusher, Squirrel-Whackers, Liesa, Island Sanctuary, Show and Tell, K'rrik, Bestial Menace, GI13–GI23), item
`if-you-do-replaced-action` (held for the user) and compile-manual-triggers-memory-2 (Lagrella, the Magpie's "this
way", whose ruling of 2022-04-29 limits it to the cards returning because Lagrella left: "This way" refers to cards
entering the battlefield as a result of Lagrella leaving the battlefield.). gaps-fixes-2, landed during the item, fixed
most of its list; what it left (Lifeline, the loop fingerprint's remaining ids, Krenko's Buzzcrusher for the user, the
latent ones) is in "Left for gaps-fixes-3" above, with Grand Melee's departed players and delve under a
spend-as-any-type permission on gaps-fixes-3's brief. New here:

- **A reading, registered by the item's review** (noticed while pinning `shuffle-instead-shuffled-by-the-owner`, not
  in a swept passage; now `modified-event-caused-only-by-a-resolving-spell-or-ability`, decided by the user on Dec 24 (a
  cost paid for a spell or ability is caused by it too: Ashnod's Altar below now counts), with
  Lich's Mirror read the same way; Kalitas, Traitor of Ghet and Rest in Peace with Hero of Bretagard and Ranar are
  `exiled-by-the-ability-whose-replacement-effect-exiles`, decided the same day: Rest in Peace and Kalitas
  exile nothing for Hero of Bretagard and Ranar): "Whenever a spell or ability causes a
  player to shuffle their library" (Psychogenic Probe; Widespread Panic's "causes its controller to") looks for the
  spell or ability resolving as the event happens (`kw/trigger_events.rs`, `CAUSED_BY_SPELL_OR_ABILITY`:
  `g.resolving`), as the engine reads a replacement effect's modified event as caused by what caused the event it
  replaced (`event_causes.rs`; Felidar Umbra's ruling of 2024-06-07: "Instead, the spell or ability will destroy the
  Aura"). So a Darksteel Colossus milled by Glimpse the Unthinkable and shuffled in triggers Psychogenic Probe, but
  one sacrificed as a cost (Ashnod's Altar) or put into a graveyard by a state-based action doesn't, though its own
  static ability makes the shuffle (CR 609.1: "Static abilities may create one or more continuous effects."; Cosi's
  Trickster's ruling of 2009-10-01 speaks of a player "instructed to do so by a spell or ability that specifically
  contains the word “shuffle” in its text"). Probed (Dec 3): 20 life after the cost, 18 after Glimpse. Not a plain
  bug: Felidar Umbra's ruling (2024-06-07, "Umbra armor doesn't destroy the Aura; rather, it changes the effects of
  the spell or ability.") supports the engine's reading, Firesong and Sunspeaker's (2018-04-27) would count Ashnod's
  Altar's cost.

### Done by triggers-fixes (Dec 4)

The triggers.rs work held for the half-2 mutation run ("Left for gaps-fixes-5" item 1, "Left for gaps-fixes-3" item
1, "Cleanup"), and that run's findings. Commits on the item's branch, landed together (the landing commit is in
docs/agents/yield.tsv).

1. **Narci, Fable Singer's "that Saga's mana value"** (mutation-2 half 2's found-not-fixed bug; CR 608.2h, 113.7a):
   a value or player read from a trigger event's object that went to a zone hidden from the ability's controller
   (`Sel::TriggerObject` finds nothing) uses its last known information (`Sel::TriggerLki`): `Game::info_sel`, used
   by power, toughness, mana value, loyalty, counters, X, base power, aggregates (`aggregates::aggregate`) and "its
   controller" / "its owner". Test `tests/cr/r608_002h_trigger_object_last_known.rs` (the Saga put into its owner's
   library; a stolen Saga returned to its owner's hand).
2. **Lifeline when every creature dies at once** (CR 603.10, 603.10a, 603.4; Lifeline's 2010-03-01 ruling): the
   trigger-time check of an intervening "if" of an ability that looks back sees the permanents immediately before
   the event (`Game::lookback_battlefield`, `Ctx::battlefield_before`) and the event's object as it was then.
   Register `lookback-intervening-if-sees-the-board-before` (new, provisional). Tests in `tests/cards/m_lifeline.rs`.
3. **GI13** (`first_time_over_batched`: "the first time [A] or [one or more B] each turn" detected per batch as one
   condition; tests in `tests/cr/r603_002c_qualified_alternatives.rs`); **GI15** (fixed by D1/D2 and item 5);
   **the delayed-trigger stamps** (delayed triggered abilities are stamped with `turn_events_seen` as they trigger,
   one-shot ones before `fire_once_delayed` and batched ones in `delayed_pending`).
4. **GI22's first part**: delayed, state and reflexive triggered abilities record their trigger time
   (`Game::stamped_now`), and `duration_windows::start` starts their "for as long as" period then (CR 611.2b,
   603.12); register `for-as-long-as-checked-continually-from-activation` updated. Test
   `tests/cr/r611_002b_trigger_time_starts_the_period.rs`.
5. **M4** (CR 801.7): the event info records which alternative of an `AnyOf` matched (`EventInfo::alternative`;
   for a batched alternative too), and `names_only_its_object` judges that alternative: Cryoshatter on a creature
   within range dealt damage by a source out of range triggers; "attacks or becomes untapped" ignores the defending
   player. Registers `range-combat-conditions-combined` and `range-damage-received-events` updated. Tests in
   `tests/cr/r801_trigger_event_parties.rs`.
6. **Cleanup**: `keyword_has_trigger`, `check_triggers`, the `Event::Sacrificed` arm of `looks_back`, the initiative
   pre-check's filter, and half 2's dead code (the `main_phases > 1` guard, `TriggerStep::Turn` and its arm, the
   first-strike exception of `BeginningOf`, the catch-all cause arm of `AbilityTriggered`) deleted.

Review (Dec 4): GI13's form qualified as a whole ("... for the first time each turn during your turn", which the
compiler makes `Where { FirstTimeEachTurn(AnyOf(..)), YourTurn }`) never triggered (its per-event alternative was
suppressed and the batch check only looked at the unqualified form): `check_batch_triggers` takes the qualifier as the
batch's condition (test `the_first_time_either_alternative_happens_each_turn_during_your_turn`). New tests: the two
GI13 alternatives at once (one trigger), a delayed ability's period started as it triggered during a resolution
(`a_delayed_abilitys_period_starts_as_it_triggers_during_a_resolution`; the earlier test only saw that a stamp was
recorded), Attendant of Vraska dying with Vraska (`tests/cr/r603_010_lookback_intervening_if.rs`, its 2018 ruling, which
supposes the look-back check), the chapter ability's own effect in the Narci tests. Register
`lookback-intervening-if-sees-the-board-before`: Attendant of Vraska's, Wretched Camel's, Bridge from Below's, Kodama of
the Center Tree's and Drizzt Do'Urden's rulings, and the engine limits below.

Left: M4's qualifier limit (a combat condition under a qualifier other than the turn conditions keeps every party),
an alternative list inside an alternative, and a batch whose events matched different alternatives of one batched
condition (both conservative); M1–M3, M5 of the half-2 report; GI22's recomputation-point check (gaps-fixes-5's
item 5). GI13's form with a batched alternative that has a condition on its whole batch, or with two batched
alternatives grouped differently, still never triggers for its batched alternatives (`first_time_over_batched`
returns `None`; no card). The look-back check of an intervening "if" sees which permanents there were, not how those
that stayed looked (Drizzt Do'Urden compares a dying Elesh Norn, Grand Cenobite's 4 power with his own power after she
left, 3, not before, 5, so the ability triggers and he gets a counter; CR 603.10's "appearance of objects immediately
prior to the event"), and doesn't apply to delayed triggered abilities, whose "if" the compiler folds into the trigger
condition or the effect (Fight for the Throne checks "if you control your commander" only as it resolves, a compiler
approximation older than this item). **Look-back appearance, delayed abilities' intervening "if", M1 and M2 fixed by
triggers-fixes-2 (Dec 4), see "Done by triggers-fixes-2"; the rest stays listed there.**

### Done by triggers-fixes-2 (Dec 4)

What triggers-fixes left ("Left" above), real cards first. Commits on the item's branch, landed together (the landing
commit is in docs/agents/yield.tsv).

1. **Drizzt Do'Urden and a dying Elesh Norn, Grand Cenobite** (`f11f4aae`; CR 603.10, 603.4): the trigger-time check
   of a look-back ability's intervening "if" sees the permanents that stayed as they looked immediately before the
   event (`LookbackSnapshot::appearance`, kept by a zone change that can be looked back at while a triggered ability
   that can look back and has an intervening "if" functions, or a delayed one waits, `triggers::may_look_back`, as
   narrowed in review; `Game::eval_intervening` puts them back for the check). Drizzt compares Norn's 4 power with his 5 and doesn't
   trigger. Register `lookback-intervening-if-sees-the-board-before` updated. Test
   `drizzt_compares_a_dying_elesh_norns_power_with_his_own_before_she_left` (`tests/cr/r603_010_lookback_intervening_if.rs`).
2. **Delayed triggered abilities' intervening "if"** (`99340a54`; CR 603.4, 603.7, 603.10): `referent_trigger` puts the
   "if" of "When [referent] [event] (this turn), if [condition], [effect]" in the trigger condition as well as the body
   (as `lose_control_trigger` and `with_intervening_if` already did), and a delayed ability that looks back checks it
   against the game immediately before the event (`delayed_intervening`). The pool's delayed "When ..., if ..." texts
   were searched: the fold changes Fight for the Throne (no rulings) and Xira, the Golden Sting ("When that creature
   dies, if it has an egg counter on it, ...", checked against the creature as it last existed; its one ruling,
   2022-09-09, "The delayed triggered ability created as Xira's ability resolves will trigger even if Xira is no
   longer on the battlefield when that creature dies.", is unaffected and still passes). Stolen Uniform already had
   it; Vigorous Charge's "if this spell was kicked" is on a "one or more" batch, stays in the body, and can't change;
   Yume, Chronicler of Valor is outside the pool (legal in no format). The Oracle renderer renders such a trigger from its bare condition
   (`intervening_bare` in `oracle/render/effects.rs`), so Xira keeps round-tripping. Tests
   `fight_for_the_throne_checks_its_commander_as_the_creature_dies`,
   `fight_for_the_throne_looks_back_at_a_commander_dying_in_the_fight`.
3. **Keyword-built "When you do" triggers stamped** (`f11f4aae`; CR 603.2, 611.2b): exert's and enlist's "When you
   do" (linked to their static abilities, CR 701.43d, 702.154a), miracle's reveal trigger (CR 702.94a) and mana's
   delayed "When that mana is spent" (CR 106.6) record their trigger time (`Game::stamped_now`), as the compiled
   reflexive abilities (CR 603.12) do. Tests `tests/cr/r603_012_reflexive_trigger_stamps.rs`.
4. **`Game::info_sel` routing** (`f11f4aae`; CR 608.2h, 400.2): `DistinctAmong`, `Extreme` and `CountSel` fall back to
   the trigger event's last known information; without last known information, the event's object is read only if it
   was in a public zone (a card drawn into an opponent's hand isn't) or is revealed (review: an opponent's hand under
   Telepathy, CR 701.20a). Tests in `tests/cr/r608_002h_trigger_object_last_known.rs`.
5. **MUTATION.md M1, M2** (`4e502b04`): the event of "a creature dying causes a triggered ability to trigger" keeps the
   dead creature's last known information (CR 801.7: judged by its controller then, not the card's owner; test
   `a_creature_dying_causes_an_ability_to_trigger_judges_it_as_it_last_existed`); "becomes unattached from a permanent"
   doesn't trigger on leaving a player (CR 603.10c; test `becoming_unattached_from_a_player_isnt_from_a_permanent`).

Left (each needs a card-less guess or shows on no pool card): M4's qualifier limit (a combat condition under a qualifier
other than the turn ones keeps every party; the pool's such qualifiers each name another party, see
`range-combat-conditions-combined`), an alternative list inside an alternative, and a "one or more" batch whose events
matched different alternatives (conservative, no card); GI13's form with a batched alternative that has a condition on
its whole batch, or with two batched alternatives grouped differently (`first_time_over_batched` returns `None`; no
card). M3 (a delayed "one or more creatures attack ... that many" ability; no card) and M5 (referents with no
antecedent; no natural text uses them) stay as notes in docs/MUTATION.md. GI22's recomputation-point check stays with
gaps-fixes-5. Phasing in the same event as a look-back check isn't undone. **Fixed by register-sweep-5's review (Dec 4),
see "Handed over by register-sweep-5".**

Review (Dec 4). Engine: (1) a look-back ability's trigger condition, not only its intervening "if", is checked against
the permanents immediately before the event (CR 603.10, `Game::looking_back_at`, shared with `eval_intervening`):
Kraven the Hunter's "a creature an opponent controls with the greatest power among creatures that player controls
dies" triggered for each of that player's creatures dying at once that was the greatest among the survivors (Hill
Giant and Grizzly Bears dying beside Llanowar Elves made it draw two cards, not one; test
`kraven_compares_a_dying_creature_with_the_creatures_dying_with_it` in
`tests/cr/r603_010a_leaving_together_as_they_were.rs`); also for delayed abilities and "one or more" batches. (2) The
appearance was kept by every zone change that can be looked back at (each spell leaving the stack included) while any
triggered ability with an intervening "if" functioned, "When this enters, if it was kicked" included, and never for a
delayed ability's intervening "if" (Fight for the Throne's): now while one that can look back functions or waits
(`may_look_back`; test `the_appearance_is_kept_only_for_an_intervening_if_that_can_look_back`); the delayed
detection works out the intervening "if" only for an event that can be looked back at. (3) `info_sel` reads a revealed
card without last known information (test `a_revealed_card_in_an_opponents_hand_is_read`). Tests: Xira's delayed
ability not triggering once its creature lost its egg counter (`xiras_delayed_ability_checks_the_egg_counter_as_the_creature_dies`,
the fold's real-card test); the aggregates test reports the three values together (a break shows each); citations
corrected: the stamp tests cited CR 603.12 and 611.2b, neither exercised (the abilities aren't reflexive in 603.12's
sense and no "for as long as" period is checked), now 603.2 (603.7 for the mana) with the keyword rules (701.43d for
exert); the M1 test also cites
801.7a (its example is the case), the M2 test 701.3d ("becoming unattached [from that object or player]"). Register
entry `lookback-intervening-if-sees-the-board-before`: every ruling of Bridge from Below and Kodama of the Center Tree,
and Xira's, quoted; its engine limits restated. Left: a look-back trigger condition that compares with permanents that
stayed (Kraven, with a lord that pumped only the surviving creature dying beside the creature) sees them as they look
after the event unless an ability with an intervening "if" that can look back keeps the appearance (a corner of a
compiled-tier card; keeping the appearance for every look-back ability would clone the permanents at nearly every zone
change); a permanent that left in a later batch of the same events is seen as it last existed then. (Both fixed by
triggers-fixes-3, Dec 4.) Seen in passing, not
this item's: Stolen Uniform's delayed ability is compiled to trigger only once (`lose_control_trigger` always sets
`once: true`), though its "this turn" (CR 603.7b) and its ruling (2025-06-06: "The reflexive triggered ability will
trigger any time you lose control of that Equipment this turn, ...") let it trigger again the same turn. **Fixed by
register-sweep-5 (Dec 4).**

### Handed over by register-sweep-4 (Dec 4)

Work item register-sweep-4 reads every "Remaining", "Left", "Not done", "deviation", "approximation", "reading",
"engine limit" and "equivalent" passage written since Dec 3 04:48 UTC (report: docs/agents/reports/register-sweep-4.md).
For gaps-fixes-5 (its brief's step 4):

- **Fixed by register-sweep-4 itself, not for gaps-fixes-5** (compile-manual-procedures' "Left", `e2d0f96`): The
  Mimeoplasm offered itself among the creature cards to exile as it entered from a graveyard (CR 614.13a: "You can't
  choose the object that will become that permanent or any other object entering the battlefield at the same time as
  that object."; the candidates now leave out `Game::entering`); Sylvan Library put the cards it puts back on top one
  at a time with no order question (CR 608.2f processes them at once, and 401.4 has their owner arrange them: one
  `move_objects` call, which asks); Ezuri's Predation paired the Beasts with the first creatures counted when fewer
  Beasts than creatures were created (its ruling of 2015-11-04: "You choose which Beast is fighting which creature an
  opponent controls."; latent for cards in scope: only Halving Season, legal in no format, halves the tokens).
- **Fixed by register-sweep-4's review** (Dec 4): Vesuvan Doppelganger's "except it doesn't copy that creature's
  color" fixed the kept color as the copy effect began, so a color an earlier copy effect gave it (Cytoshape cast in
  response to its upkeep ability) stayed after that effect ended (CR 514.2, 613.1; 707.9c: the object "retain[s]" its
  values, which the layers work out again each time). `Modification::KeepsOwnColor` is now applied in layer 1a
  (`Game::apply_copy_values`) with the color the copy effects applied before it give the object.
- **Handed over**: nothing (the sweep is complete). The other plain gaps the swept passages name are on a list already
  (the triggers.rs ones on triggers-fixes' brief; GI16 L1–L3, GI17's parts and the static permissions' link on
  gaps-fixes-5's), and the one reading found unregistered is registered by the item
  (`copy-exception-color-retained-from-earlier-copy-effects`, provisional: Vesuvan Doppelganger's kept color while an
  earlier copy effect applies).

### Handed over by register-sweep-5 (Dec 4)

Work item register-sweep-5 reads every "Remaining", "Left", "Not done", "Found, not fixed", "deviation",
"approximation", "reading", "engine limit", "conservative" and "equivalent" passage written since Dec 4 09:51 UTC
(report: docs/agents/reports/register-sweep-5.md).

- **Fixed by register-sweep-5** (`dba7d95c`): Stolen Uniform's "When you lose control of that Equipment this turn, if
  it's attached to a creature you control, unattach it." triggered only the first time: `lose_control_trigger`
  compiled every delayed "lose control" ability to trigger once, though one with a stated duration triggers each time
  its event occurs (CR 603.7b: "A delayed triggered ability will trigger only once—the next time its trigger event
  occurs—unless it has a stated duration, such as “this turn.”"; its ruling of 2025-06-06: "The reflexive triggered
  ability will trigger any time you lose control of that Equipment this turn, ..."). Test
  `tests/cards/register_sweep_5.rs`. A compile of the pool (the 32,111 cards of docs/verified-cards.tsv) finds 58 other
  delayed abilities with a stated duration compiled to trigger once, and every one says "next" ("When you next cast an
  instant or sorcery spell this turn", "At this turn's next end of combat", "at the beginning of your next main phase
  this turn"), which triggers once (603.7b: "the next time its trigger event occurs").
- **Fixed by register-sweep-5's review** (`49ee11a3`): the look-back battlefield (`triggers::battlefield_before`)
  didn't undo phasing in the same events, and `until::check_untils` phases in a permanent phased out "until" a
  permanent leaves the battlefield as those events are flushed (CR 610.4: "A second one-shot effect is created
  immediately after the specified event. This second one-shot effect causes the permanent to phase in."), so Lifeline
  ("Whenever a creature dies, if another creature is on the battlefield, ...") triggered when Planar Cleansing
  destroyed it, Oubliette and the only creature at once, seeing the creature Oubliette had phased out (treated as
  though it didn't exist then, CR 702.26b), and the dead creature returned at the end step. The implementer had
  counted this engine limit as no difference ("no ability in the pool phases permanents and moves one onto or off the
  battlefield in one resolution"); Oubliette, The Moment (verified) and Out of Time phase permanents out until they
  leave the battlefield. Test `tests/cards/register_sweep_5.rs`
  (`a_creature_phasing_in_as_oubliette_leaves_wasnt_there_for_lifelines_look_back`).
- **Latent gaps, confirmed listed** (plain bugs the CR settles that no card in scope shows, so none is a reading; each
  needs more than a small change):
  1. triggers-fixes-2's conservative limits ("Done by triggers-fixes-2" above), CR 801.7 ("A triggered ability doesn’t
     trigger unless its trigger event happens entirely within the range of influence of its source’s controller."):
     a combat condition under a qualifier other than the turn ones keeps every party of the event (M4's qualifier
     limit; the pool's such qualifiers each name another party, and "attacks while saddled" can't attack out of range,
     CR 801.3); an alternative list inside an alternative, and a "one or more" batch whose events matched different
     alternatives of one condition, keep every party unless each alternative names only its object (no card). The
     registered reading they fall short of is `range-combat-conditions-combined` (provisional), which states them.
  2. GI13's two forms, CR 603.2 ("Whenever a game event or game state matches a triggered ability’s trigger event,
     that ability automatically triggers."): "the first time [A] or [one or more B] each turn" with a batched
     alternative that has a condition on its whole batch, or with two batched alternatives grouped differently, never
     triggers for its batched alternatives (`first_time_over_batched` returns `None`; no card).
  3. M3 (docs/MUTATION.md, triggers.rs half 2): a delayed "one or more creatures attack ... that many" ability would
     count each attack event's report of the whole declaration (`delayed_batches::triggered_by_batch` lacks
     `check_batch_triggers`' case for `Attacks` amounts); no card creates such a delayed ability.
  4. L1 of the resolve.rs sample (docs/MUTATION.md), CR 608.2h ("If an effect requires information from the game
     (such as the number of creatures on the battlefield), the answer is determined only once, when the effect is
     applied.") and 611.2d: `lock_filter_amounts` fixes a restriction's amount as the effect begins only when it refers
     to the resolution (X, a stored value, a choice, a target's or the triggering object's power, toughness or mana
     value); an amount that is information from the game ("the number of cards in your hand", "this creature's power")
     is read again each time the restriction is checked. No card: a compile of the pool finds no restriction created
     by a resolving spell or ability with such an amount. Not small: the amounts that must stay open are those about
     the object the restriction is checked for, which the filters name with more than one variable (`vars::AFFECTED`,
     and `vars::TESTED` in a `Filter::ValueCmp`, The Kingpin of Crime's "creatures you control with toughness greater
     than their power"), so locking the rest needs each told apart.
  5. A payment that does something itself and also has an alternative is still counted as an optional action in a
     loop (the resolve.rs sample's review), CR 732.6 ("If a loop contains an effect that says “[A] unless [B],” where
     [A] and [B] are each actions, no player can be forced to perform [B] to break the loop. If no player chooses to
     perform [B], the loop will continue as though [A] were mandatory.") and 104.4b: Rhystic Lightning ("deals 4 damage
     to any target unless that permanent's controller or that player pays {2}. If they do, ...") and Crooked Scales
     ("destroy target creature you control unless you pay {3} and repeat this process") say "unless" in so many words;
     Imprison, Transmute Artifact and Winter's Chill ("If you do, [C]. If you don't, [A]" in one payment) are
     "unless"s under the registered reading `if-you-dont-pay-as-unless-in-loops` (provisional; the entry says so). A
     compile of the pool finds these five cards (six payments) and no other; none can be part of a loop of
     mandatory actions (spells, an activated ability, and Imprison's abilities triggered by an activation or by an
     attack or block). Not small:
     `shortcuts::is_unless_payment` can't simply count every payment with an alternative, since the Adversaries' "you
     may pay {1}{G} any number of times" compiles to one whose alternative only records that the paying stopped, and
     17 chained payments ("unless that player sacrifices a nonland permanent of their choice or discards a card",
     Torment of Hailfire) have the next payment as their alternative.
  6. gaps-fixes-5's "each player" instruction no part of which sets the number ("Done by gaps-fixes-5" above), CR
     608.2c: the number read after it ("the life lost this way") is the one from before the instruction, as after an
     `Effect::If` whose condition didn't hold, where none was lost this way. No card: gaps-fixes-5's scan found six
     cards reading the number after an "each player" instruction, none with a number set before it.
  7. The actions.rs sample's "Not fixed" (its yield row), CR 722.3c ("As a permanent with a prepare spell gains the
     prepared designation or phases in prepared, its controller creates a copy of that object in exile ... This copy
     remains in exile for as long as the prepared permanent remains on the battlefield and has the prepared
     designation.") and 704.5e: a prepared permanent that phased out and back in before state-based actions removed its
     copy keeps the old copy (`designations::phased_in`) rather than getting a new one. No card: nothing in the pool
     phases a permanent out and in again without a state-based action check in between (the cards that phase
     permanents in, Time and Tide, The Pandorica, Oubliette, The Doctor's Childhood Barn, do it in a resolution or a
     turn-based action of its own, or, Oubliette's, immediately after it leaves the battlefield, CR 610.4, long after
     the creature phased out).
- **Reachable, not small** (listed above, "Done by triggers-fixes-2", review): a look-back trigger condition that
  compares a creature with permanents that stayed sees them as they look after the event unless an ability with an
  intervening "if" that can look back keeps their appearance (CR 603.10: "using the existence of those abilities and
  the appearance of objects immediately prior to the event"): Kraven the Hunter (compiled) with an opponent's lord
  that pumped only the surviving creature dying beside the creature. Also, latent: a permanent that left in a later
  batch of the same events is seen as it last existed then (both stated as engine limits in
  `lookback-intervening-if-sees-the-board-before`). **Both fixed by triggers-fixes-3 (Dec 4, `5991957f`), see "Done by
  triggers-fixes-3".**
- **Reachable, not small, found by the review** (triggers-fixes-2 had called it "can't change"): a delayed
  triggered ability on a "one or more" batch keeps its intervening "if" in its body only, so it triggers and goes on
  the stack when the condition is false, against CR 603.4 ("When the trigger event occurs, the ability checks whether
  the stated condition is true. The ability triggers only if it is; otherwise it does nothing."): Vigorous Charge
  (compiled; "Whenever that creature deals combat damage this turn, if this spell was kicked, you gain life equal to
  that damage."), cast unkicked, puts its delayed ability on the stack each time the creature deals combat damage
  (the review's probe), where it does nothing. Only its presence differs (priority with it on the stack; a "counter
  target activated or triggered ability" spell can target it). The fix needs `delayed_batches::triggered_by_batch` to
  check a `Where` condition for each group it triggers for, and `referent_trigger` to fold the "if" for batches too. **Fixed by
  triggers-fixes-3 (Dec 4, `5991957f`), see "Done by triggers-fixes-3".**
- **Not gaps**: M5 (a compiled referent, `TriggerPlayer` of "the final chapter ability of a Saga you control
  resolves", that no natural text produces); GI22's recomputation-point check (no engine action changes and restores
  such a condition without a recomputation, as register-sweep-4 found).

### Done by triggers-fixes-3 (Dec 4)

Work item triggers-fixes-3 fixed the two reachable trigger gaps register-sweep-5 handed over, and the latent "later
batch" limit (commit `5991957f`; tests `tests/cards/triggers_fixes_3.rs`; register entry
`lookback-intervening-if-sees-the-board-before` updated).

1. **Vigorous Charge's intervening "if"** (CR 603.4: "When the trigger event occurs, the ability checks whether the
   stated condition is true. The ability triggers only if it is; otherwise it does nothing."): `referent_trigger` folds a
   delayed ability's intervening "if" into its trigger condition for a "one or more" batch too
   (`Where { Batched .. }` under its duration), and `delayed_batches::triggered_by_batch` checks it for each group it
   would trigger for (against the game immediately before the events when it looks back, `Game::eval_intervening`);
   a delayed ability that triggers only once is used up only by a group that meets it, and "one or more opponents
   each" keeps the first such group, as for printed abilities. Its events that look back are matched against the game
   before them too (`Game::looking_back_at`; latent: no delayed batch ability in the pool looks back). Cast unkicked,
   Vigorous Charge's delayed ability no longer goes on the stack. A compile of the pool's delayed batch abilities
   (15 cards) finds Vigorous Charge the only one with an intervening "if"; Garruk, Curse Breaker's and Pure Intentions'
   conditions are on each event (`Batched { Where .. }`) and unchanged.
2. **Kraven the Hunter's look-back comparison** (CR 603.10: "using the existence of those abilities and the
   appearance of objects immediately prior to the event"): the permanents' appearance is kept at a zone change that
   can be looked back at also while a triggered ability (or a delayed one) that can look back has a trigger condition
   that reads other permanents (`lookback_reads::reads_other_permanents`: an aggregate over permanents, a comparison
   with another object, another object's characteristic), and the condition reads it (it was already checked through
   `Game::looking_back_at`). The pool's printed abilities this keeps it for: Kraven the Hunter, and Syr Vondam, Sunstar
   Exemplar (its "while its power is 4 or greater" is about the leaving permanent itself: no difference). (The review
   added a player controlling a number of permanents, devotion, domain and a value picked among objects to the forms
   read, and stopped counting the event's object as it last existed, `Sel::TriggerLki`, as another object; no card of
   the pool changes.) Cost, `mtg-sim --games 200` (games/s, five runs each, the same machine): before 14.3, 14.2,
   13.8, 14.9, 15.0; after 15.3, 14.7, 14.6, 14.2, 14.7 (no measurable change); after the review's fix, interleaved with the before binary later on a slower machine: before 12.4, 13.4, 12.6, after 11.9, 12.4, 12.1, at most about 5%, within the runs' spread); `--random-decks --games 200`: 2.5
   before, 2.4 after (one run each).
3. **The "later batch" limit**: a permanent that left in a later batch of the same events (an "instead" instruction
   in the middle of an event splits it, CR 603.10) is seen, by an ability looking back at an earlier batch, as it was
   immediately before that batch when the appearance is kept (`Game::looking_back_at` swaps it in for every permanent
   of the look-back battlefield; `appearance_before` leaves out those that left in the batch itself, which keep their
   last known information). The review (Dec 4) kept such a permanent the object that left (not live, with its last
   known status, `GameObject::left_battlefield`): swapped in whole, a creature attacking as it left was read as removed
   from combat, so "if you control an attacking creature" didn't see it (test
   `a_creature_leaving_in_a_later_batch_is_still_attacking_for_the_look_back`).

Left: an ability that starts to function or wait within the events (after the zone change that would have kept the
appearance) doesn't have it; a batch's events use the appearance of its first zone change that kept one (both stated
as engine limits in the register entry; no card known to show either). **Confirmed latent and listed by
register-sweep-6, with the `reads_other_permanents` blind spots; its once-only batch choice fixed, see "Handed over by
register-sweep-6".**

### Handed over by register-sweep-6 (Dec 10)

Work item register-sweep-6 reads every "Remaining", "Left", "Not done", "Found, not fixed", "deviation",
"approximation", "reading", "engine limit", "conservative" and "equivalent" passage written since Dec 4 16:27 UTC
(report: docs/agents/reports/register-sweep-6.md).

- **Fixed by register-sweep-6** (`fb0f8824`; 3. in `cf60ccfd`; 4., the review's, in `e8f58a53`):
  1. The casting.rs sample's "Not fixed" (docs/MUTATION.md): `can_play_land_now` had no caller (deleted); and an
     activated ability's offered X wasn't narrowed by what the parts of its cost other than mana can pay: Martyr of
     Spores ("{1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature gets +X/+X until end
     of turn.") with one green card in hand was offered X up to 6 (the objects that could pay such parts), and an X
     it couldn't pay was refused as the cost was paid (CR 601.2h: "Partial payments are not allowed. Unpayable costs
     can’t be paid."; 602.2b; 733.1). The greatest X offered is now the greatest at which the cost could be paid
     (an optimistic check in `Game::activate_inner`), as for a spell's X (`default-numbers`); the default is
     unchanged. Test `tests/cr/r602_002b_activated_ability_x_offered.rs`.
  2. triggers-fixes-3's once-only batch: a delayed triggered ability without a stated duration about a batch of
     simultaneous events grouped per object or player took the first group that met its intervening "if", without
     asking, against CR 603.7b ("If its trigger event occurs more than once simultaneously and the ability doesn’t
     have a stated duration, the controller of the delayed triggered ability chooses which event causes the ability
     to trigger."). Its controller now chooses (`delayed_batches::triggered_by_batch`), as for one matched event by
     event (`Game::fire_once_delayed`). Latent: the pool's 15 delayed batch abilities all have a stated duration.
     Test `tests/cr/r603_007b_once_only_delayed_batch.rs` (a hand-built ability).
  3. Found with 2.: such an ability was used up by a group whose event wasn't entirely within its controller's range
     of influence (CR 801.7: "A triggered ability doesn’t trigger unless its trigger event happens entirely within
     the range of influence of its source’s controller."), its trigger then dropped as out of range
     (`check_batch_triggers` leaves the batch's triggers outside the range out after `triggered_by_batch` has
     removed it): P1's creature, within P0's range, dealing damage to P2, outside it. A group outside the range is
     now left out before one is chosen, and the ability waits for the next one, as one matched event by event does.
     Latent, like 2. Test `tests/cr/r801_delayed_trigger_range.rs`
     (`a_once_only_delayed_batch_ability_isnt_used_up_by_an_event_partly_outside_range`).
  4. Found by the review with 1.: an activated ability's X was bounded only by the mana, the objects and the
     counters on permanents (`activation_costs::x_bound`), not by what else a part that uses X pays with, so "Pay X
     {E}" (compiled as a player's counters, which `Game::x_bound_of_parts` also counted as counters on permanents)
     stopped below the player's energy: Chthonian Nightmare ("Pay X {E}, Sacrifice a creature, Return this
     enchantment to its owner's hand: Return target creature card with mana value X from your graveyard to the
     battlefield."), with ten energy, Grizzly Bears and Ulamog's Crusher in the graveyard, was bounded by the three
     objects, so no value made the Crusher a target and the ability couldn't be activated (CR 107.3a, 602.2b; its
     ruling of 2024-06-07: "Energy counters are a kind of counter that a player may have. They're not associated
     with any specific permanents."). The bound now takes each part's own (`x_bound_of_parts`: the player's counters
     of that kind, life, library, what "waterbend {X}" can tap), as for a spell's X. Reached by Chthonian Nightmare
     and HELIOS One (verified) and Sphinx of the Revelation. Test
     `tests/cr/r602_002b_activated_ability_x_offered.rs`
     (`chthonian_nightmare_is_offered_x_up_to_the_energy_it_could_pay`).
- **Registered by register-sweep-6**: whether a delayed triggered ability without a stated duration whose intervening
  "if" is false when its event occurs is used up (CR 603.7b, 603.4): the engine keeps it waiting, event by event and
  for a batch alike (the review of triggers-fixes-3 stated it for batches); provisional entry
  `once-only-delayed-trigger-waits-past-a-false-intervening-if`. No card in the pool can show it (Xira, the Golden
  Sting's is the only such ability whose event isn't the beginning of a step, and its creature dies once).
- **Latent gaps, confirmed listed** (no card in scope shows any of them; none is small):
  1. The casting.rs sample's review: a cost part with no limit of its own ("blight X", CR 701.68a: "To “blight N”
     means to put N -1/-1 counters on a creature you control.") on a spell without "X can't be greater than ..."
     keeps a practical bound, the greater of the mana available and 20, for the greatest X offered and the default
     (`x_bound_of_parts`), where the player may choose any X (CR 107.3a). No card: Soul Immolation is the pool's
     only spell with "blight X", and it has a cap. Not a fix so much as a policy: such a part has no greatest
     value, so a card with one would need `default-numbers` to name its default and the decision a bound to offer
     (the entry states the limit).
  2. triggers-fixes-3's "Left", CR 603.10 ("using the existence of those abilities and the appearance of objects
     immediately prior to the event"): the appearance a batch's events are looked back at with is the first one a
     zone change of the batch kept (`triggers::appearance_before`), and an ability that starts to function or wait
     within the events, after the move that would have kept it, doesn't have it. Latent: an ability that needs the
     appearance and functioned before the events makes the batch's first move keep it, so a difference needs one
     that began functioning between two moves of one batch, which by 603.10 doesn't trigger on those events at all;
     it can show only where `check_batch_triggers` takes the abilities of every move's look-back snapshot in the
     batch (a nearby limit of the same kind). No card known.
  3. The look-back appearance is kept for a trigger condition that reads other permanents only when the condition
     has one of the forms `lookback_reads::reads_other_permanents` lists (an aggregate over permanents, a comparison
     with another object, another object's characteristic); a condition reading another permanent through any
     other form (a filter matched against another object, say) would read it as it is after the event (CR 603.10).
     Latent: a compile of the 32,111 cards of docs/verified-cards.tsv finds 2,533 trigger conditions that may look
     back (printed and delayed; 801 of them keyword-defined, which count as able to), of which the lists flag Kraven
     the Hunter's, Syr Vondam, Sunstar Exemplar's, Fight for the Throne's and Stolen Uniform's; every other one
     reads only the event's object, the source (its zone, its chosen type, what it's attached to), the event's
     history, or players.
  4. The layers.rs sample's review: `key_order` breaks the ties of one object's continuous effects in a layer by
     ability uid, from a process-wide counter (a card's own abilities get theirs as it's first compiled in the
     process, keyword-derived ones as the keyword is first derived, `keyword_impls::derived_abilities_keyed`), so an
     own and a derived ability of one permanent could apply in another order in another process (the determinism
     property, docs/PROPERTIES.md). Latent: the review's compile of 32,817 cards found only ties that commute
     (additions in layer 7c; Blade of the Oni's effects on different objects). The CR orders effects with the same
     timestamp no further (613.7: "An effect with an earlier timestamp is applied before an effect with a later
     timestamp."; 613.7a: a static ability's effect "has the same timestamp as the object the static ability is
     on"), so a card whose same-object ties don't commute would also need a register entry for the order.
- **Checked, not gaps**: `requirement-search-budget` (decided, a deviation): the combat.rs review's real case (an
  attacker that must be blocked, or Trove of Temptation's requirement, obeyable only by the first of eighteen
  creatures) was a plain bug within the decision, fixed by the search's bound; whether it calls for the exact method
  is the user's call (docs/agents/finish-line-plan.md §5); its Affects line now names the requirements only the
  search obeys. `default-numbers` (decided): the casting.rs review's corrections are plain consequences of CR
  202.3e, 601.2e and 701.67a and of the spell's own cap (its Decision says so).

### Handed over by register-sweep-7 (Dec 10)

Work item register-sweep-7 reads every "Remaining", "Left", "Not done", "Found, not fixed", "deviation",
"approximation", "reading", "engine limit", "conservative" and "equivalent" passage written since `dbd6066d` (Dec 10
06:09 UTC): mutation-2's multiplayer/range.rs sample and its review, verified-refresh-final, register-sweep-6's own
"Remaining" and "Handed over" (report: docs/agents/reports/register-sweep-7.md).

- **Fixed by register-sweep-7** (tests in `tests/cr/r801_007a_judged_before_or_after_the_event.rs`,
  `tests/cr/r603_010a_a_card_leaving_a_graveyard_looks_back.rs` and
  `tests/cr/r603_002c_batch_grouped_by_controller_as_it_last_existed.rs`; each fails with its fix reverted):
  1. The range.rs review's "Not fixed (for the user)": a "put into [a zone] from anywhere" trigger judged a permanent
     (or spell) that left for that zone as it last existed under its controller, where CR 801.7a ("use the game
     state before or after the event as appropriate ... See rules 603.6 and 603.10.") with 603.6c ("An ability that
     triggers when a card is put into a certain zone “from anywhere” is never treated as a leaves-the-battlefield
     ability, even if an object is put into that zone from the battlefield.") and 603.10's normal rule ("objects
     that exist immediately after an event are checked") points to the card where it went, its owner's (CR 108.4a).
     With a limited range of influence, P0's Profane Memento didn't trigger for a creature P1 (within range) owned and
     P2 (out of range) controlled dying, nor The Gitrog Monster for P0's own Forest that P2 controlled. The event's
     information now records that the trigger condition saw the object in its new zone
     (`EventInfo::seen_in_new_zone`, set by the `TriggerCond::ZoneChange` arm), and `range::event_in_range` judges it
     and a batch's objects there. Completed by the review: each object of a "one or more" batch is judged as its own
     event was matched (the field lists the objects seen in their new zones), not as the batch's first event was, so
     Ranar the Ever-Watchful with Lich's Mastery exiling a card from P0's hand and then a permanent P0 controlled and
     an out-of-range player owned no longer failed to trigger (as first written, the card first made the batch judge
     the permanent in its owner's exile); `a_batch_judges_each_object_as_its_own_event_was_matched_ranar`.
  2. Found with 1., a plain bug in every game: a "leaves your graveyard" trigger matched a card that left the
     graveyard for the battlefield as the permanent it became, as an enters ability does, where CR 603.10a lists
     "abilities that trigger when a card leaves a graveyard" among those that look back in time. Desecrated Tomb and
     Syr Konrad, the Grim didn't trigger for Heliod, Sun-Crowned returned without devotion (Heliod's ruling of
     2020-01-24: "It's always a creature card in other zones, regardless of your devotion to its color."), nor
     Desecrated Tomb for Ojer Taq, Deepest Foundation returning transformed into a land. The `ZoneChange` arm now looks back unless the
     trigger condition itself is about entering the battlefield. With it, the range check judges a card that left a
     graveyard as it last existed there, by its owner (`event_object_in_range`), so Desecrated Tomb triggers when a
     player out of its controller's range (with different ranges, CR 801.2a) reanimates a card from that
     controller's graveyard.
  3. The range.rs review's latent `BatchPer::ObjectController` grouping (no pool card groups departures that way):
     a "one or more" batch grouped by its objects' controllers grouped creatures that died by their owners (the
     controllers of the cards in the graveyard). It now groups them by the players who controlled them as the
     ability that looked back saw them (`Game::event_object_controller`), printed and delayed abilities alike.
- **Registered by register-sweep-7** (provisional, for the user): `land-play-replaced-into-another-zone` (verified-
  refresh-final's "For the user": a played land its own "instead" puts into the graveyard counts as the land played
  but isn't announced as played, while one Containment Priest exiles is; **decided by the user, Dec 23: played in both
  cases**), pinned by
  `tests/cr/r305_002a_land_play_replaced_elsewhere.rs`; `together-targets-replaced-by-the-first-group` (verified-
  refresh-final's "targets that must go together are still filled in by the engine"), pinned by
  `tests/cr/r101_004_opponents_in_apnap_order.rs` (decided by the user on Dec 23: the targets that fit are kept and the
  player is asked for the rest). Completed (every ruling of the cards they
  name, quoted): `range-player-damage-events` (Vengeful Pharaoh's other four), `land-play-replaced-by-its-own-instead-is-played`
  (six lands' and Containment Priest's), `together-choice-completed-by-the-player` (Jötun Grunt's, Night Soil's,
  Atraxa's, The Capitoline Triad's); and, by the review, `range-damage-received-events` (Pain for All's first ruling in
  full), `range-combat-conditions-combined` (Bilbo's Ring's ruling, Luminous Wake's second in full) and
  `lookback-intervening-if-sees-the-board-before` (Austere Command's second in full). `default-numbers` (decided) says
  the review of register-sweep-6's change is a plain consequence of CR 107.3a with 602.2b and 601.2h.
- **Gaps, confirmed listed** (plain bugs, not small; none is a reading):
  1. verified-refresh-final's "Together choices": the search for objects that go together gives up after 10,000
     steps (`target_groups::search`, used by `find_together`, `fit_together` and `any_number_payable`), and a set
     that exists then isn't found. Reachable by a real card on a contrived board: Fabrication Foundry ("{2}{W}, {T},
     Exile one or more other artifacts you control with total mana value X: Return target artifact card with mana
     value X or less from your graveyard to the battlefield.") with twenty artifacts of mana value 7 (Myr
     Battlesphere) and six of mana value 1 (Sol Ring) can't be activated for X = 6, even answered with the six
     artifacts that pay it ("can't pay AnyNumberOf"; a probe of work item register-sweep-7), against CR 601.2h and
     602.2b (the cost can be paid); with five artifacts of mana value 7 it can. Fixing it needs an exact search (for a
     total, a count of reachable sums), in `target_groups.rs`; the decided deviation `requirement-search-budget` is
     the same kind of limit, which the user accepted for combat.
  2. verified-refresh-final's "Cost of a face-down land": a land's play cost is computed while the card exiled face
     down is still face down, though CR 406.3a turns it face up "just before the player announces that they are
     playing the card". No card in scope: only Glade of the Pump Spells (a playtest card, legal nowhere,
     docs/DEFERRED.md) has a cost to play.
- **Handed to gaps-fixes-6** (running alongside; listed here so this file has them): Land Equilibrium's sacrifice
  done from the game-wide rider queue before Heart of Yavimaya enters; Lightstall Inquisitor's "enters tapped"
  lost when Heart of Yavimaya's replacement discards the land play's own move, the other order never offered (a
  reading to register if the CR leaves it open); a Default answer to the first question of a choice that must go
  together taking the candidates in the caller's order.

### Handed over by layers-perf-1's review (Dec 12)

Found by the review of work item layers-perf-1 (payment planner and triggered mana; details in
docs/agents/items/layers-perf-1.md, Review), not fixed there.

- **Multiplied mana of chosen types in the payment planner.** **Fixed (engine-fixes-dec23, Dec 23):** the planner
  keeps units of one type together as runs (`Production`, `OneType`), so Relic of Sauron, Gilded Lotus, Sage of the
  Maze, Axebane Guardian and the rest are multiplied exactly, and the ability's own choice follows the plan
  (`ManaSource::planned`, `Game::mana_planned`). Tests: `tests/cr/r106_012b_multiplied_mana_payment_plans.rs`.
- **What's left of the mana that pays a filter's cost.** **Fixed (engine-fixes-dec23's review, Dec 23):** the cost of a
  mana ability that costs mana is planned together with the rest of the payment (`mana_abilities/filters.rs`), which also
  mends what planning them apart did wrong: a filter's cost took the first sources there were, even those the rest needed
  (Izzet Signet with a Forest and a Swamp for {G}{U}{R}), and a filter was planned to make what it made before its cost
  took what it counts (Nykthos and a creature sacrificed for its {2}). Tests: `tests/cr/r605_filter_mana_abilities.rs`.
- **Payments with mana abilities that cost mana that the planner misses** (pre-existing; engine-fixes-dec23's review,
  which compared the planner with a search of every way to pay; payments that need two such abilities, Izzet Signet
  and Golgari Signet for {U}{R}{B}{G} with two lands, are found since engine-fixes-dec23-6): one where a mana ability
  is made to make less (Tolarian Academy under Damping Sphere, once an artifact is sacrificed so that it makes one
  {U}), and one where a permanent whose mana ability costs mana is then sacrificed for the cost of another's (Krark-Clan
  Ironworks takes the first of two Celestial Prisms for the {2} of the second), and one whose {B}
  K'rrik, Son of Yawgmoth lets its controller pay with life (Graven Cairns or Blood Celebrant with no other mana, for
  {R}). (Since the review of engine-fixes-dec23-6, an object tapped for one planned cost is then sacrificed for
  another, Springleaf Drum's creature, and several that cost mana are paid for with what takes objects, Phyrexian
  Tower for two Signets. Since the review of property-tests-3's merge, Dec 26, a creature whose own mana ability
  sacrifices something is then sacrificed for the cost of one that costs mana: Priest of Yawgmoth, for Selvala, Heart of
  the Wilds with Phyrexian Altar.) And one whose permanent is sacrificed for its own mana cost (rulesguru-2: Blood Celebrant to
  Phyrexian Tower) isn't planned with mana already in the pool for that cost: with {G} there, Nomadic Elf's {1}{G} and
  the Tower don't pay {W}{B}. At most eight activations of those that cost mana are planned (`mana_abilities/filters.rs`,
  `plan_with_several`); of one that neither taps nor sacrifices its permanent at most three until the review of
  property-tests-3's merge (Dec 25). Underestimates; no plan has mana that can't be made. Size: M.
- **A mana ability whose cost takes cards from the graveyard isn't planned with a card another mana ability puts there**
  (older; found by the review of property-tests-3's merge, Dec 26, on random boards paid by hand): Blood Pet and Molt
  Tender ("{T}, Exile a card from your graveyard: Add one mana of any color.") pay {B}{G} with an empty graveyard (601.2g:
  the Pet is sacrificed, then its card exiled), but the spell isn't offered, and the greatest X can be too small. The same
  with Titans' Nest, Rubble Rouser, Cryptex (Blood Vassal is evidence 3), Thornvault Forager (three Blood Pets) and
  Jack-o'-Lantern sacrificed to Krark-Clan Ironworks. (The cost's own parts and delve do count such cards:
  `cost_order::spend_with_fed_cards`, `kw/delve.rs`.) A way: as a last resort, activate one that puts a card there on a
  copy of the game, as `feed_first` does, and plan the rest from that; `potential_mana_count` has to count it too, and a
  payment that fails mustn't try many copies. An underestimate: a player can activate them with priority first. Size: M.
- **A card cast from a graveyard is still counted there while castability is judged** (pre-existing; leftovers-dec23-1's
  third review, by random boards paid by hand): Crypt of Agadeem ("{2}, {T}: Add {B} for each black creature card in your
  graveyard.") counts the black creature card that Underworld Breach would let its player cast, so a spell one {B} too
  expensive is offered, and the cast is reversed (`castability-is-optimistic`). Size: S. **Done (engine-fixes-dec24-2, Dec 25):**
  `SpendContext::casting`, for every mana ability that counts or needs cards there.
- **Two type-dependent triggered mana abilities on a source with more than 16 ways** (two Kinnan, Bonder Prodigy
  with Axebane Guardian and two other creatures with defender): planned for each type one unit could be, with what
  both add for the mana surely made (`each_type_of_one_unit`), so a payment needing their mana of two different
  types isn't found (an underestimate; no plan has mana that can't be made). Size: S.
- **The card of a permanent whose own mana ability costs mana isn't planned for what exiles cards from the graveyard**
  (older, register `default-cost-helpers`; on real cards by the review of property-tests-3's merge, Dec 26): Grim
  Lavamancer ("{R}, {T}, Exile two cards from your graveyard: This creature deals 2 damage to any target.") with one card
  in the graveyard, Chromatic Star ("{1}, {T}, Sacrifice this artifact: Add one mana of any color."), a Mountain and an
  Island isn't offered, though the Star would be the second card (601.2g-h, 602.2b); nor is Lightning Bolt escaping with
  Underworld Breach, two other cards, the Star and a Mountain. (With Lotus Petal both are.) With a Swamp as the only land
  the default payment does sacrifice the Star for {R} and exile it, so there the list leaves out what the payment does. A
  way: `cost_order::sacrificed_for_own_mana` lists these permanents too, `filters.rs::begun_and_rest` counts a filter's
  card, `kw/delve.rs` doesn't refuse such plans, and `activate_plan` doesn't skip what pays for such a filter
  (`cost_sources`) when there's mana enough without it. The random boards that leave these payments out on purpose have to
  expect them then (`r601_002g_filters_and_fed_cards_on_small_boards`, `r601_002g_graveyard_exile_costs_on_small_boards`,
  `r702_066a_delve_on_small_boards`). An underestimate: a player can activate the ability with priority first. Size: M.
- **Gemstone Mine's card for delve** (pre-existing; the same review): "If there are no mining counters on this land,
  sacrifice it" puts it into the graveyard as its last mana is made, but the payment doesn't count that card, so a
  spell only it makes castable isn't offered. (Other parts of a cost that exile cards from the graveyard do count it
  since the review of property-tests-3's merge, Dec 25.)
- **Mana abilities the payment never activates** (pre-existing; engine-fixes-dec23's review, which compared the mana
  the planner expects of every kind of mana ability, at most two cards of each, with the mana it makes, under 38 sets of
  effects that change or add mana). An agent has to activate them with priority first, and a spell only they could pay
  for isn't offered: those of cards in a hand or a graveyard (Elvish Spirit Guide, Simian Spirit Guide,
  Jack-o'-Lantern; `sources_inner` lists permanents only), those whose cost has X or "any number of" (Fountain of
  Cho, Calciform Pools, Crucible of the Spirit Dragon, Blue Mana Battery, Haruspex, Kyren Toy, Hazel of the Rootbloom,
  Rasputin, the Oneiromancer), and those whose cost collects evidence, forages or untaps another permanent (Cryptex,
  Thornvault Forager, Benthic Explorers). Size: S each. ("Activate only as an instant" and "only as a sorcery" can't be
  met during a payment, CR 602.5d-e: Lion's Eye Diamond, Diamond Lion, Rhystic Cave, Grinning Ignus.) **Done
  (property-tests-3, Dec 25):** all of these are planned, as a last resort (register `automatic-mana-payment`). Thornvault
  Forager too by engine-fixes-dec24-2, Dec 25.
- **Snowfall's mana isn't planned** (pre-existing; found by the same review among the 71 supported cards with a triggered
  "whenever ... is tapped for mana" ability). "Its controller may add an additional {U}" is optional, and
  `triggered_mana_units` counts only what an ability adds for sure, so an automatic payment of a cumulative upkeep cost
  taps an Island for each {U} (and asks as each is tapped whether to add the other): with an Island and two {U} to pay, the
  player has to tap the Island first. An underestimate. Size: S.
- **Triggered mana abilities out of range of the player who taps** (older; found by reading in the review of
  property-tests-3's merge, Dec 26, not played out): with the limited range of influence option a triggered ability
  doesn't trigger unless its event happens within the range of its source's controller (801.7), but
  `mana_abilities.rs::mana_triggers` doesn't look at `multiplayer::range`, so a Mana Flare too far away would count for a
  payment, which then can't be made. An overestimate. Size: S.
- **An effect that changes only some of the types an ability chooses among** (pre-existing; the same comparison):
  Processing Plant's "{W}, {U}, {B}, or {C}" under Hall of Gemstone ("instead of any other color") is planned as the
  chosen color, without its {C}; likewise a Plains that adds one mana of any color (Chromatic Lantern) targeted by
  Quarum Trench Gnomes ("colorless mana instead of white mana") as {C} alone (`mana_change::apply_units`). Size: S.

### Cleanup (dead code named by mutation reports)

- Never reached: `hand_graveyard_grammar.rs` `s_activated_abilities_of_graveyard_cards` and `zone_move_grammar.rs`
  `s_activated_abilities_of_exiled`, with the custom modifications they make (`kw/hand_graveyard_actions.rs`,
  `kw/zone_moves.rs`, `render/custom_more.rs`): `r613_abilities_of_objects.rs`, which comes first, compiles the same
  wordings, and no card's compiled form has them (leftovers-dec23-1's review, Dec 23).
- triggers.rs (mutation-2/triggers half 1): `keyword_has_trigger`, `check_triggers`, the `Event::Sacrificed` arm of
  `looks_back`, the no-op filter of the initiative pre-check (`319:36` at `45bb684`). **Deleted (triggers-fixes,
  Dec 4).**

---

## Known gaps from the owner's list: status

- Copying activated abilities (CR 707.10): works. Rings of Brighthearth, Strionic Resonator, Lithoform Engine
  and Illusionist's Bracers are supported; `copy::copy_spell` (copy.rs) copies stack abilities, also from last
  known information. Jaya's Phoenix / Leori stay unsupported only because "copy the next loyalty ability you
  activate this turn" isn't parsed (a delayed `AbilityActivated` trigger + copy is expressible).
- Gaining control of a spell on the stack: works (Aethersnatch, Commandeer supported; tests
  tests/cr/r112_spells.rs, tests/rulings/r_s22_misc.rs). A permanent spell enters as its new
  controller's: that player makes the choices for it and their effects apply to it, not the
  caster's (fixed Dec 23, review of research-settled-1's point 2;
  tests/cr/r110_002b_taken_permanent_spell_enters.rs). The card of a spell Desertion counters
  is a new object: no effect on the spell applies to it, it wasn't cast, and nothing was paid or
  chosen for it (same review; tests/cr/r614_006_countered_this_way.rs). No card gains control
  of an ability.
- Which player put counters: confirmed gap, G08.
- Per-object controller for multi-object effects (Rakdos Charm): expressible today (`Effect::ForEach` +
  `DealDamage { source: Sel::Var, to: ControllerOf(Var) }`), so the card itself is a parsing gap; the
  remaining engine part (each iteration is a separate event batch instead of simultaneous damage) is in G10.
- Linked abilities (CR 607): exile links (`Sel::Linked`, `CreatorLinked`), chosen values, noted information,
  craft/devour/champion links all exist; the missing case is a linked *target/player* (G15) and the linked
  enchant quality (G28).

## Dropped items (for audit)

### Stale: fixed since they were reported (checked in code or by card/ruling status)
- Rebound (kw/rebound.rs; rebound vs Leyline choice: kw/mod.rs `resolved_destinations`, Staggershock ruling
  cited); persist, undying, bestow, umbra armor, crew, reconfigure, saddle, teamwork, living metal, convert,
  explore, incubate, manifest/cloak/manifest dread, venture/Undercity/initiative, job select (trigger timing
  fixed), companion setup (start.rs:225, 323), hidden/double agenda, Attraction junkyard
  (attraction_cards.rs:61), Infinity/harness.
- Turning permanents face down (Backslide, Master of the Veil supported) and CR 712.16 (facedown.rs:76-83);
  flip cards (flip.rs; Bushi Tenderfoot supported; Kitsune Mystic and Nezumi Graverobber fail only on their
  flip conditions, a parsing matter).
- Mana value of back faces and melded permanents (mana_value.rs:45-80); merged/melded permanents leaving the
  battlefield (merge.rs:516, `found_all`), mutate 730.2j; Rooms lock/unlock/copy (rooms.rs).
- Cloudshift/Momentary Blink/Ephemerate return; statics in several zones (Teferi, Mage of Zhalfir supported);
  flash with "sacrifice if cast at instant speed" (`CastInfo::instant_timing`); "Tap an untapped creature you
  control" ignoring summoning sickness (casting.rs:2395); search may find nothing (library.rs:101-135); CR
  701.20d (reveal.rs), 701.24g (actions.rs:141), 205.3d (object.rs:44), 205.1a (layers.rs:1517); suspend's
  haste duration (kw/suspend.rs:268); granted blitz/escape/flashback and per-face graveyard casting
  (next_spell::cast_grant_keywords, kw/escape.rs:54, kw/flashback.rs:67); commander damage per card
  (commander_rules.rs:311); creatures that crewed it (kw/crew.rs `CrewRecord`); assist mana recorded
  (kw/assist.rs:123); 901.10 plane owner leaving (planechase.rs:651-); Emperor deploy
  (multiplayer/deploy.rs) and adjacency (multiplayer/attack.rs); shared team turns 805.4d/805.7
  (teams.rs, triggers.rs:500, 1913); kicker and other additional costs vs reductions; dual-land payment;
  temporary cost changes (oracle/patterns/costs_for_a_duration.rs); "if the {2}{U} cost was paid"
  (spell_costs.rs `alternative_cost_name`); redirection shields and "a source of your choice" (recent
  commits); Adventure exile on resolution (adventure.rs); the ante zone and Contract from Below
  (tests/cr/r407_ante.rs; the remaining ante cards are G33); wishes; Alms
  Collector / draw replacements (draw_rules.rs); hybrid announcement vs reductions (cost_rules.rs:74-99);
  split second (casting.rs:906-910); trample/assign-as-though-unblocked hook (kw/assign_as_though_unblocked.rs).

### Parse-only (the engine can execute it; the compiler doesn't recognise the phrase)
- Rakdos Charm (see above); Admonition Angel / Parallax Wave / Wormfang Behemoth (linked exile via
  `MoveEv.source`, `Sel::Linked`); Jaya's Phoenix / Leori; Siege Behemoth / Ruxa / Invasion of Ikoria (grant
  of `MAY_ASSIGN_UNBLOCKED`); Teferi, Time Raveler-style temporary flash permissions (player
  `FlashPermission`); Academy Manufactor (replacements already return several token events, so the 3^n
  ruling holds); Blossombind ("can't have counters" = `PutCounters` + `Prevent`); Stifle-style "counter target
  activated ability from an artifact source" filters; "spend mana as though it were mana of any type" for
  exiled cards (`Effect::SpendAnyTypeMana`); Mox Diamond / Lotus Vale "If ~ would enter, ... instead";
  Lich-style "draw that many instead"; group "if a creature would die this turn, exile it instead"
  (`Effect::AddReplacement`); "top or bottom of their library" as an effect (Vanish from Sight, Run Behind
  supported); Cultivate/Kodama's Reach split destinations; protection from "the chosen player";
  becomes-a-copy exception varieties; trap and Case "To solve" history conditions (`turn_events` +
  `Condition::AllTriggerConditionsThisTurn`, per-turn `Value`s); pronoun/antecedent tracking ("they", "those
  creatures", "that creature"), "where X is" ordering, reflexive/ability-word paragraph joins; equip, ward
  and cumulative-upkeep cost phrasings; X-less "you may pay {X}" (`bind_x_for_payment` only matters for
  Martyr of Frost, whose X is defined).
- Sticker-sheet cards ("{TK}{TK} — 1/5", about 100 unsupported lines): the sticker mechanic is implemented
  (stickers.rs, `StickerSheet`, `choose_sheets`), but nothing compiles Scryfall sticker-sheet cards into
  `StickerSheet`s; tests build them by hand. A data/compiler task, not an engine gap.
- Imminent Doom's "that much" compiling to the cast event's amount (a compile error, not an engine gap).

### Out of scope (owner decision)
- Contraptions (rulings S24 #5-7, S25 #1, S28 #7-8, S35 #13-17; 45 cards) and host/augment (S01 #89-101, S19
  host ruling; `oracle_hardening_mechanics.rs` already reports them unsupported).

### Not required by the Comprehensive Rules (owner may opt in)
- Un-set/playtest mechanics outside the CR (CR 100.7): last strike (Extremely Slow Zombie, Garbage Elemental),
  "cast ... as though they were the card Colossal Dreadmaw" (The Colossal Dreadmaw, The Heron Moon, Mystery
  Booster 2 playtest), choosing people outside the game, Sly Spy, number-word modification (Truss, More or
  Less), flavor-text counting (Hardy/Fluros of Myra's Marvels).
- Alchemy digital-only mechanics not in the CR: perpetually (~239 unsupported lines), seek (~130),
  spellbook/draft (~100), intensify, specialize, double team, boon. (Conjure is already implemented.)

### Not engine rules gaps (tooling, agents, heuristics, or rulings the CR supersedes)
- Hidden information (what a player may see: `facedown::can_look_at`, `LookAtHand` only logs, forecast and
  ninjutsu reveal queries): owned by docs/agents/items/agent-api.md.
- `legal_actions` over-offering (check-only payment ignores CR 106.6 restrictions; convoke/improvise counted
  twice; sacrifice-for-mana planner conflicts): the real cast/activation is validated and rolled back;
  exactness is required by the agent-api item.
- Mana planner heuristics (AnyOneColor(n) planned as separate units, no symmetry breaking, replacement order
  during planning): actual payments are validated.
- Loop detection (104.4b) and fragmented loops (732.3) heuristics, shortcuts as priority actions only.
- CR 733.1: reversing every mana ability of an illegal action is allowed ("may"); the library exception has
  no current mana ability that moves, reveals or shuffles library cards.
- Deck legality (deck.rs, attraction deck checks) is an API callers use; interchangeable names (no Scryfall
  data).
- Rulings the current CR supersedes: Mossfire Egg and the other Eggs, Charmed Pendant and Deranged Assistant
  (CR 605.1a, revision effective 2026-08-07), MDFC "can't transform" rulings (CR 701.27g, 712.3; the Marvel's
  Spider-Man CR update effective 2025-09-19).
- Ambiguous/unsettled readings: ward on a copy that keeps its targets, granted changeling vs layer 4,
  Grand Melee planeswalking readings of 701.31a/b. (Panharmonicon and Torpor Orb on a card leaving a
  graveyard as it enters: decided by the user, Nov 12, register `ability-triggered-cause-is-the-event`.)
- No current card affected: keyword-derived activated/triggered abilities added after layer 6, "can't have
  [keyword]" at the end of layer 6, `Filter::zone()` returning None for `Or`, `Value::DistinctNames` greed,
  legend rule with chained interchangeable names, copies made from LKI losing saved context/splices
  (stack.rs:1042 drops `saved_ctx`; no storm/epic/casualty card references it), bestowed Aura status ending at
  the next SBA check, Word of Command's resolution window.
- UI-only: "discard up to N" asking twice, per-card dredge prompt, ordering identical tokens.

---

## Apparent conflicts (Nov 5)

Rulings that rulings-2 left uncited (OPEN) because they seem to contradict the card's current Oracle text
(data/oracle_cards.jsonl.gz, snapshot 2026-09-24); the engine follows the Oracle text. For
ruling-conflicts-2.

- **Homicide Investigator** (rulings-P005): ruling-conflicts-2 case 2, conclusion D (no reading reconciles
  them, nothing dated makes either outdated). The 2024-04-12 ruling "... Homicide Investigator's ability triggers
  for each of them." is Midnight Reaper's per-creature ruling (2018-09-20) with the name swapped, against both
  sentences of the Oracle text ("one or more ... die"; "triggers only once each turn"). The engine follows the
  Oracle text (register `homicide-investigator-triggers-once`). Decided by the user on Nov 5 (policy
  `ruling-contradicting-oracle-gives-way`): the ruling is exempt in `docs/rulings-exemptions/rulings-P005.tsv` and logged
  in `docs/RULING_DISCREPANCIES.md` (item register-decisions-nov5).
- **Lich** (rulings-P096): resolved, ruling-conflicts-2 case 3, conclusion B in part. The September 2010 Update
  Bulletin (Matt Tabak, 2010-09-22; Oracle update announced to go live 2010-09-24) changed "When Lich leaves the
  battlefield, you lose the game" to "When Lich is put into a graveyard from the battlefield, you lose the game";
  the 2011-01-01 ruling is the rewrite of the 2010-08-15 one. The outdated clauses ("You lose if any one of the
  Liches leaves the battlefield", "greater than 0 at the time the Lich leaves the battlefield") are exempt with
  the change named and dated in `docs/rulings-exemptions/rulings-P096.tsv`; the rest of both rulings is cited in
  `tests/rulings/r_p096_lich.rs`, which also tests exile, bounce and Rest in Peace not triggering it.
- **Rimescale Dragon** (rulings-P096): ruling-conflicts-2 case 4, conclusion D in part. The ruling is Rimefeather
  Owl's same-day ruling (2006-07-15) with the name swapped. Its "whether or not it put the ice counters on them"
  is cited; its "all permanents" contradicts the Oracle (and printed) "Creatures", which the engine follows
  (register `rimescale-dragon-creatures-only`). Decided by the user on Nov 5 with Homicide Investigator: "all
  permanents" is exempt in `rulings-P096.tsv` and logged in `docs/RULING_DISCREPANCIES.md`.
- **Run Out of Town** (rulings-P140). Oracle: "The owner of target nonland permanent puts it on their choice
  of the top or bottom of their library." Ruling 2022-04-29: "That permanent's controller chooses whether to
  put it on the top or bottom of the library. If the target permanent is made up of multiple cards (due to
  mutate or meld, for example), that permanent's controller puts all of them on the top or all of them on the
  bottom. They do not need to reveal the order those cards were put into the library this way." The Oracle
  text has the owner choose, the ruling the controller; they differ for a permanent another player controls.
  The engine follows the Oracle text (`run_out_of_town_follows_its_oracle_text` in
  `tests/rulings/r_p140_tuck.rs`), as for Desynchronize, Unlucky Drop, Aether Gust and
  Sudden Setback, whose rulings say the owner chooses. Resolved by ruling-conflicts-3, case 1: the Streets of
  New Capenna Release Notes (2022-04-20) have the same note with "owner" for "controller" (twice); a
  copying error, set aside under `ruling-contradicting-oracle-gives-way` (`rulings-P140.tsv`, logged in
  `docs/RULING_DISCREPANCIES.md`); its third sentence is cited.
- **Caller of the Untamed** (rulings-P025, left uncited). Ruling 2016-08-23: "If you have more than one Caller
  of the Untamed in your deck, you may reveal any number of them and exile that many creature cards you
  drafted that aren’t in your deck. You’ll choose which one to copy at the time you choose the value of X while
  activating the ability." The decided interpretation `x-defined-by-target`
  (`docs/interpretations/stack-casting-costs.md`, "Decided by the user, Nov 4") has, in its Affects line, "the
  card is chosen as the ability resolves, so X must be the mana value of one of those cards and the card
  chosen is one with that mana value". The two differ only when two exiled cards share a mana value (which
  one is copied: chosen during activation by the ruling, as the ability resolves by the interpretation). Not a
  CR conflict: CR 107.3c and 607.3 support the ruling; following it needs a non-target choice made during
  activation. Resolved by ruling-conflicts-3, case 2 (A): 601.2b's sentence for an X defined by a later choice
  (CR effective 2016-09-30, explained with Caller of the Untamed in the Kaladesh Update Bulletin) has the card
  chosen as X is announced; the engine now does so (`kw/choice_defining_x.rs`), and the ruling is cited.
- **Araumi of the Dead Tide** (rulings-P024, left uncited). Ruling 2020-11-10: "If the creature card has {X}
  in its mana cost, you can choose any value for X, but the value you choose won't apply to the tokens that are
  created. X will be 0 for those tokens." Araumi grants encore with "The encore cost is equal to its mana
  cost." (reminder: "Exile the creature card and pay its mana cost: ..."). CR 107.3h: "If an effect instructs a
  player to pay an object’s mana cost that includes {X}, the value of X is treated as 0 unless the object is a
  spell on the stack. In that case, the value of X is the value chosen or determined for it as the spell was
  cast." (and 107.3g: "If a card in any zone other than the stack has an {X} in its mana cost, the value of
  {X} is treated as 0, even if the value of X is defined somewhere within its text."). Varolz, the
  Scar-Striped (2013-04-15) and Young Deathclaws (2024-03-08), which grant scavenge with the same wording
  ("The scavenge cost is equal to its mana cost."), have the opposite ruling: "If the creature card you
  scavenge has {X} in its mana cost, X is 0." Only Araumi's first sentence conflicts (107.3a, letting the
  player announce an X in an activation cost, would support it if 107.3h didn't apply). The engine follows CR
  107.3h for both (X is 0 for the cost: `a_scavenged_card_s_x_is_0` in `tests/rulings/r_s27_mana_value_x.rs`
  and `araumi_encore_cost_and_tokens_have_x_0` in `tests/rulings/r_p024_x_values.rs`, which cites no
  ruling); the Araumi ruling's second sentence (the tokens' X is 0) holds either way. Undecided: the user
  decides with ruling-conflicts-2. Investigated in ruling-conflicts-3, case 6 (D): the ruling is in the Commander
  Legends Release Notes as is (2020-11-06), 107.3h dates from the CR effective 2015-01-23 (the Fate Reforged
  Update Bulletin: "Any other time, X is 0."), and no change since explains it; the engine keeps X 0
  (provisional `x-in-a-cost-equal-to-a-cards-mana-cost-is-0`), the second sentence is cited, and the ruling is
  logged in `docs/RULING_DISCREPANCIES.md` as inconsistent. Decided by the user on Nov 5 (evening): the first
  clause is set aside as inconsistent (`rulings-P024.tsv`), and `x-in-a-cost-equal-to-a-cards-mana-cost-is-0`
  is decided.
- **Arbiter of Knollridge** (rulings-P014, left uncited). Oracle: "When this creature enters, each player's
  life total becomes the highest life total among all players." Ruling 2007-10-01: "In other multiplayer
  formats, each player's life total is set to the highest life total within their range of influence. These
  changes happen at the same time. For example, if each player has a range of influence of one, and the players
  in the game are Alice (4 life), Barry (8 life), Carrie (11 life), and Doug (7 life), in that order, then
  Alice's life total will become 8 and Barry and Doug's life totals will each become 11." CR 801.10: "Spells and
  abilities can’t affect objects or players outside their controller’s range of influence. The parts of the
  effect that attempt to affect an out-of-range object or player will do nothing. The rest of the effect will
  work normally." CR 801.11: "If a spell or ability requires information from the game, it gets only
  information from within its controller’s range of influence. It doesn’t see objects or events outside its
  controller’s range of influence." and its second example: "In the same game, Rob is sitting to the right of
  Alex. Coat of Arms will boost Rob’s creatures based on what creatures are controlled by players within Alex’s
  range of influence, including the player sitting to Alex’s left, who’s out of Rob’s range of influence." The
  ruling measures each affected player's own range; the CR measures the controller's, and no controller gives
  the ruling's example (the three players within the controller's range all get the same total; the fourth is
  unaffected). The other rulings on range of influence use the controller's range: Imperial Mask (2007-05-01)
  "Only teammates within the range of influence of Imperial Mask's controller will get a token." and
  Benediction of Moons (2006-02-01) "... players who have been eliminated or who are outside your range of
  influence don't count toward the total." Not checked: whether the Comprehensive Rules of 2007 said otherwise
  (the archived CR texts weren't reachable from that session). Arbiter's other two rulings (life-gain triggers,
  Two-Headed Giant) are cited. The engine follows CR 801.10 and 801.11: with Alice controlling it, Alice, Barry
  and Doug become 8 and Carrie keeps 11 (`arbiter_of_knollridge_with_range_of_influence_uses_its_controllers_range`
  in `tests/rulings/r_p014_catch_up.rs`, which cites no ruling). Undecided: for the coordinator. Investigated
  in ruling-conflicts-3, case 7 (D): the CR current as of 2007-10-01 already had 801.10 and 801.11 word for word
  (as 601.10 and 601.11; its Coat of Arms example was then narrower still, the players in range of both), so no
  rules change explains the ruling; logged in `docs/RULING_DISCREPANCIES.md` as inconsistent. Decided by the user
  on Nov 5 (evening): set aside as inconsistent, as Gnoll War Band's was (`rulings-P014.tsv`, register
  `arbiter-of-knollridge-uses-controllers-range`).
- **Fiery Annihilation** (rulings-P047, left uncited). Oracle: "Fiery Annihilation deals 5 damage to target
  creature. Exile up to one target Equipment attached to that creature. If that creature would die this turn,
  exile it instead." Ruling 2024-11-08: "If the target creature is an illegal target when Fiery Annihilation
  begins to resolve, the target Equipment (if any) won't be exiled." Searing Blaze's ruling (2010-03-01) on the
  same structure (a second target described by the first: "target creature that player or that planeswalker's
  controller controls") goes the other way: "If either target is illegal by the time Searing Blaze resolves, it
  still deals damage to the other target." (cited in `tests/rulings/r_p007_targets.rs` with the player given
  hexproof). (Memory's Journey's, 2011-09-22, "Target player shuffles up to three target cards from their
  graveyard into their library", was listed here as going the other way too: "If the player is an illegal target
  by the time Memory's Journey resolves, the spell will have no effect, even if the cards are still legal
  targets." It doesn't: its cards stay put, as Fiery Annihilation's Equipment does, because the illegal player is
  the one who would shuffle; it agrees under every reading. Corrected by ruling-conflicts-4.) CR 608.2b ends: "If part of
  the effect requires information about an illegal target, it fails to determine any such information. Any part
  of the effect that requires that information won't happen." Read as being about the effect's instructions, it
  doesn't touch a later target's requirement, which is checked in its first part ("it checks whether the targets
  are still legal"), and an Equipment still attached to a creature with protection from red is still "attached
  to that creature" (Searing Blaze's ruling; the engine). Read as covering what a target's requirement needs
  ("that creature", "that player", "that planeswalker's controller"), the Equipment's legality needs information
  about the illegal creature and the exile doesn't happen (Fiery Annihilation's ruling); that reading would also
  reverse Searing Blaze's ruling and the engine's `anchor-target-chosen-first` decision
  (Glyph of Delusion: a creature that a Wall which has left the battlefield blocked stays a legal target). A lead
  for the conflict case, not checked here (the archive at https://github.com/pit142857/mtg-cr wasn't reachable
  from this session): as recalled, not verified, the 608.2b of the Comprehensive Rules of Searing Blaze's time said
  the opposite of the present sentence ("The effect may still determine information about illegal targets, though,
  and other parts of the effect for which those targets are not illegal may still affect them."). If the archive
  confirms it and dates the change,
  Searing Blaze's ruling would be outdated on this point and Fiery Annihilation's would
  follow the present rule. The engine agrees with Fiery Annihilation's ruling when the creature has left the
  battlefield (the Equipment is no longer attached to it, so it's no longer a legal target: fixed in rulings-P047,
  `target_legality` in `eval.rs`, set by `Game::is_legal_target` for every way a target is chosen or checked;
  `fiery_annihilation_equipment_target` and `a_trigger_finds_no_equipment_attached_to_its_dead_source` in
  `tests/rulings/r_p047_die_exile.rs`), and with Searing Blaze's when the creature is still there but illegal
  (protection from red): the Equipment, still attached to it, is still a legal target and is exiled.
  Investigated in ruling-conflicts-4, case 1 (D, unresolved). The lead holds: 608.2b had "The effect may still
  determine information about illegal targets, though, ..." until the CR effective 2015-03-27, and today's
  sentence from the CR effective 2015-07-17; "or a target that's become illegal" left 608.2g in the CR effective
  2016-07-22. But later rulings show the change wasn't read as reaching the check of a target whose requirement
  names an illegal target: on the same structure Yosei, the Morning Star (2017-11-17): "If the player becomes an
  illegal target, the target permanents are tapped, but the player doesn't skip their untap step."; and Run Away
  Together (republished 2025-11-17, after Fiery Annihilation's): "... can still determine its controller only to
  check whether the other creature is a legal target. ..."; so Searing Blaze's ruling isn't outdated. On the exact
  structure the post-2015 count is one each way (Yosei vs Fiery Annihilation); the literal CR, Run Away Together
  and the analogy of 115.9b (an illegal target's "current information is used, even if it's not currently legal")
  support the engine's reading. Engine unchanged; new provisional register entry
  `dependent-target-checked-against-an-illegal-target`, pinned by
  `fiery_annihilation_exiles_equipment_still_attached_to_an_illegal_creature` and
  `yosei_taps_the_permanents_of_a_player_who_became_an_illegal_target` (`tests/rulings/illegal_anchor_targets.rs`);
  Memory's Journey's, Witness the Future's and Yosei's player rulings cited; Fiery Annihilation's ruling stays
  uncited and unexempted and is logged in `docs/RULING_DISCREPANCIES.md` as inconsistent. Undecided: for the user
  (set it aside as inconsistent, recommended, or reverse the entry). Found in the item's review and fixed:
  "controlled by different players" (Run Away Together, Chaos Mutation, Lagrella, Protector of the Wastes,
  Cloud's Limit Break, Modify Memory, Kitsune) was compared among the legal targets only, so an illegal target
  never counted against the other: with the illegal creature now controlled by the other's controller (a
  control change in response), the other was still returned, against Run Away Together's ruling. `holds_on_resolution`
  in `target_groups.rs` now compares it with every target chosen, by last known information for one that has
  left, as it already did "controlled by the same player"
  (`run_away_together_compares_the_other_creature_with_an_illegal_one`). Gaea's Blessing and Witness the Future
  (`target_player_shuffles_target_cards_does_nothing_if_the_player_is_illegal`) also pin the entry: with the
  player illegal they still resolve (a draw, a look at four) only because the cards stay legal targets.
  Decided by the user Nov 7 (work item user-questions-nov7, Part A): asked whether attachment differs from
  control, the investigation found nothing in the CR that makes the kind of relationship matter, so the entry is
  decided as recommended and Fiery Annihilation's ruling is set aside as inconsistent (exempt in
  `docs/rulings-exemptions/rulings-P047.tsv`; Down for Repairs' ruling now cited too, by
  `down_for_repairs_destroys_the_attraction_of_a_player_who_became_an_illegal_target`).
- **Stone Calendar** (rulings-P033). Ruling 2004-10-04: "You may choose not to apply Stone Calendar’s cost
  reduction effect." Oracle: "Spells you cast cost {1} less to cast." Resolved by ruling-conflicts-4, case 2 (B,
  outdated): the ruling glosses an "up to" Oracle wording (Forge's card script, 2011-12-30: "Spells you cast cost
  up to {1} less to cast."), which the Oracle update that went with Bloomburrow removed from it and six other cost
  reductions (MTGJSON data in taw/magic-search-engine: commit e2b33f13, 2024-07-24, still "up to"; the next,
  1e5a15c7, 2024-07-29, not). The cost rules didn't change (CR 601.2f "minus all cost reductions"). Exempt in
  `docs/rulings-exemptions/rulings-P033.tsv` and logged as outdated; the engine always applies the reduction
  (`stone_calendar_reduces_what_you_pay_not_the_mana_cost` in `tests/rulings/r_p033_generic_only.rs`).

## CR 2026-11-06 follow-ups (cr-update-2026-11)

Left by the review fixes of work item cr-update-2026-11 (Dec 12).

- **Clean-room replacement reference, 614.13a** (S). `crates/mtg-replace-ref` still models the old 614.13a: an
  effect modifying how a permanent enters can't choose objects *entering* at the same time
  (`engine.rs`, the `cands` filter on `self.entering` / `self.chosen_for_enter`, ~l.1335-1342), but not objects
  *leaving* a zone at the same time, nor does it narrow the restriction to choices of objects that will change
  zones. The engine follows the CR of 2026-11-06 (`zones::changing_zones_with_entering`,
  `entry_replacement_order::moves_objects`; register `entering-cards-may-be-revealed`). A separate clean-room update (from
  the CR text only) so that `mtg-replace-compare` agrees with the engine on leaving objects.
- **614.13a for "as enters" costs, and for a batch whose only battlefield entry comes from a replacement redirect.**
  **Fixed (engine-fixes-dec23, Dec 23):** the costs that choose objects to sacrifice, discard, exile, return to hand or
  put on a library leave out what changes zones with the entering permanent (`casting.rs`, `cost_sets.rs`), and a move
  redirected to the battlefield is an entry of its batch (`entry_actions.rs`). Tests:
  `tests/cr/r614_013a_costs_and_redirected_entries.rs`.
- **Round-trip rendering.** **Fixed (engine-fixes-dec23, Dec 23):** assimilate, the 903.5e static and "if you've faced a
  dilemma this turn" render (`tests/cards/roundtrip_cr_2026_11.rs`).
- **Dilemmas: untested paths** (S). **Done (user-decisions-dec23-a, Dec 23).** A triggered ability removed after its
  modes were chosen still counts (the user's decision), `kw::dilemma::retract` is gone, and the mode stays recorded in
  `modal_history` likewise; tested with copies and reversed spells in `tests/cr/r700_017_dilemma.rs`. Left (S, no
  card): CR 700.2b says that a mode that "would be illegal (due to an inability to choose legal targets ...)" can't be
  chosen; when the opponent who will choose a target isn't known yet, a mode is offered if any opponent could choose
  one, so the controller can then pick an opponent who can't.
- **Left by user-decisions-dec23-a** (Dec 23):
  - **Done (engine-fixes-dec23-4, Dec 23):** a battle leaving the battlefield is judged through its protector too
    (801.2d; register `leaving-event-owner-not-judged-for-range`, provisional); "Do this only once each turn" (603.2h)
    records whether the offer was taken (Amzu, G'raha Tia, Lucy MacLean); "Discard a card, then draw a card. When you
    discard ..." (Fiery Encore, Torrent Sculptor, Summon: Kujata) and "If you do, ... If you don't, ..." (Ravenous
    Vampire, Entrails Feaster, Crovax the Cursed with Solemnity) aren't changed by the instruction in between; one
    sentence's damage is one event for Liquid Fire, Cone of Flame, Serpentine Spike, Firespout and Grim Contest; Long
    River Lurker returns the creature it exiled; copy effects compiled apart from "enter as a copy" (Cursed Mirror with
    March of the Machines) apply after Gather Specimens (616.1b-c).
  - **Done (its review, Dec 23):** an action chosen is taken for "do this only once each turn" as soon as it's chosen,
    by that player only, and not when it can't be chosen (`once_each_turn.rs`: Lucy MacLean's own token, a stolen
    Nykthos Paragon, Carpet of Flowers with no Islands, Calix with nothing to copy, life that can't be gained); copy
    effects as a permanent enters apply in the order chosen (Cursed Mirror with Essence of the Wild or Infinite
    Reflection), one that copied Primal Clay makes its choice, and one that became Lotus Vale is still Lotus Vale after
    its "instead" (register `instead-of-entering-keeps-the-copy`); what one source deals one recipient at once is one
    event (Char at yourself with Urza's Armor; register `one-source-one-recipient-at-once-is-one-damage-event`,
    provisional); a permanent that leaves the game with its owner left the battlefield as it last existed there (Super
    Shredder, Nikara, The Ozolith, revolt; 603.6c, 800.4a).
  - `dig_steps.rs` `take` counts a card Grafdigger's Cage keeps where it is as started; `simultaneous.rs` sets
    `prev_happened` in two places without clearing `only_started`. No card needs either.
  - No card needs these yet: per-player counters replaced with none (`simultaneous.rs` `Plan::Counters`), several
    kinds of tokens created together (`for_each_events.rs`), an instruction between a replaced action and "When you
    do" (the reflexive ability triggers), and "You may draw a card. When you do" when Notion Thief's controller
    drew instead.
- **A merged permanent with a double-faced token component.** **Fixed (engine-fixes-dec23, Dec 23):** the component keeps
  both faces (`merge::double_faced_card`), so the permanent can't be turned face down and the component transforms
  (`tests/cr/r730_merging.rs`).
- **`zones::as_enters_moves_objects` duplicating `entry_replacement_order::effect_reach`'s list.** **Fixed
  (engine-fixes-dec23, Dec 23):** one list, `entry_replacement_order::Reach` (`moves_objects`).
- **Other rulebreaker wordings** (903.5e): only "A deck with this commander can have [types] cards of any color
  identity[ and any basic land cards]" compiles (`oracle/patterns/r903_commander_deck.rs`); other playtest
  rulebreaker abilities (legal nowhere) stay unsupported.
  **Done (cards7-deck, Dec 30)** for the printed ones: a mana value, "any land cards", colors chosen for some kinds of
  cards, no maximum deck size (`commander_rules::DeckRule`).
- **Commander Draft with Mystery Booster Commander Edition's boosters** (903.13f; found by cards7-deck, Dec 30): the CR names
  only Commander Masters, but the set's release notes ("Game Variant: Commander Draft") give its drafts two rules.
  **Done (cards7-deck's review, Dec 30):** commanders of one or fewer colors are considered to have partner
  (`check_commander_draft_deck` with `MYSTERY_BOOSTER_COMMANDER`).
  **Open** (M): a player with a two-color deck and one commander of one of its colors (or none of either color) may add the
  color (or two) to the deck's color identity; it's on an emblem in the command zone, which "a color in your commander's color
  identity" (Command Tower) sees. That needs the colors as a parameter of the deck check and in `commanders_identity`, and a
  game whose player has no commander.

## Left by leftovers-dec23-1 (Dec 23)

Found by its review; all pre-existing.

- **Two reductions don't reach a monocolored hybrid symbol** (S; against the decided `hybrid-half-for-a-reduction`): harmonize
  (Songcrafter Mage gives Flame Javelin harmonize; a creature with power 2 tapped and two Mountains: not offered;
  `kw/harmonize.rs`, applied after the halves are announced) and "its mana cost reduced by {2}" (Flash with Magmablood
  Archaic and {R}{R}: can't be paid; `mana_abilities.rs` `mana_cost_to_pay_less`). Both should try each half, as
  `hybrid_halves::reduced` does for the other reductions.
  **Done (engine-fixes-dec24-2, Dec 25):** both, offering, and keywords' own costs; harmonize's and offering's are part of the total cost (601.2f).
- **Improvise, delve and assist can't pay the generic half of a monocolored hybrid symbol** (S; 107.4e, 702.126a, 702.66a):
  Spectral Procession with Inspiring Statuary, two artifacts and two Plains, and Flame Javelin with Teval, Arbiter of
  Virtue, two cards in the graveyard and two Mountains aren't offered. Convoke only with a creature of the symbol's color.
  **Done (engine-fixes-dec24-2 and xmage-tests-2, Dec 25):** `kw::settle_payment`, convoke too.
- **The greatest X offered for Atalya, Samite Master** ("Spend only white mana on X.") counts all the mana available (S):
  an ability with another choice of X can fail and be reversed (register `default-numbers`).
  **Done (engine-fixes-dec24-2, Dec 25):** and Drain Life's, Consume Spirit's and Soul Burn's.
- **The costs reference activates mana abilities for a cost without mana** (S; clean-room: `crates/mtg-costs-ref/src/pay.rs`
  `Searcher::new`), against 601.2g ("If the total cost includes a mana payment, ..."): a permanent sacrificed for mana could
  then be exiled for another part of a cost of {0}. The comparison cleared the abilities (`costs_diff/mod.rs` `paid_in`).
  **Done (engine-fixes-dec24-2, Dec 25):** the reference (its reading 29); `paid_in` is gone.
- **The costs reference is slow with a great X** (S, speed; clean-room: `exists` in `crates/mtg-costs-ref/src/pay.rs`): Divine
  Deflection with X = 3,000 and Blaze with X = 2,000, in the records of `r104_004b_loops_whose_damage_goes_up_and_down`, take
  most of the 19 minutes of a comparison over the engine's tests. **Done (engine-fixes-dec24-2, Dec 25):** it works on
  counts of equal objects and equal mana, checked against the old search on random boards.
- **More permanents than needed can be sacrificed for mana** (S; policy, no rule broken): the automatic payment, delve's
  included, takes the first plan that pays, except where the graveyard is fed for another part of the cost. **Mostly done (diff-triage-3,
  Dec 24):** nothing is sacrificed that the rest of the payment can do without (`cheapest` in `mana_abilities.rs`). Two permanents still are where a
  third would do alone: Night's Whisper ({1}{B}) with two Blood Pets and a Blood Vassal sacrifices the Pets.
  **Done (engine-fixes-dec24-2, Dec 25).**
- **A creature can't be both tapped and sacrificed for one cost** where the two are different parts of it or a mana ability's
  cost and a part (S; 118.3, 601.2h: tapped first, then sacrificed; `match_sacrifices` gives each object one use).
  **Done (engine-fixes-dec24-2, Dec 25).**
- **Foraging** (S): Food is offered to be sacrificed to forage under Yasharn, Implacable Earth ("Players can't pay life or
  sacrifice nonland permanents to cast spells or activate abilities."); and Thornvault Forager's mana ability that forages
  isn't planned in payments, nor does it leave alone what the cost being paid needs when it's activated for one.
  **Done (engine-fixes-dec24-2, Dec 25).**
- **614.13a isn't checked by every payment** (S; no printed case found): `sacrifices_jointly_payable`, `need_of` and mana
  abilities can count a permanent that leaves along with the one entering.
- **Parts of a cost that unattach an Equipment** aren't among those judged together with the parts that take cards from the
  graveyard (S; `cost_order.rs` `Takes`).
- **Ways to pay that the list of castable spells doesn't try** (S; register `castability-is-optimistic`; a missing legal play): when the
  cheapest total cost has no mana in it (so no mana ability can feed what it exiles from the graveyard, 601.2g), two optional costs
  together and a target that makes the spell cost more aren't tried. The same would hold for an activated ability with {X} that exiles
  a fixed number of cards, and for spree on a cost of Phyrexian symbols alone; no printed card has either.
- **Slow or endless games** (M, speed): Horn of Gondor's Humans double every turn until the game hangs (`mtg-sim --seed 990000
  --only 357 --players 2 --random-decks --max-turns 100`); escaping Nethergoyf with 60 to 100 cards in the graveyard takes 3
  to 14 seconds to list the legal actions and up to 53 to cast, and exiles far more cards by default than needed
  (`target_groups::find_group`). **Done (engine-fixes-dec24-2, Dec 25):** the fewest cards with enough card types are found without trying
  sets of cards (`with_card_types`), and mtg-sim ends a game with more than 1,000 permanents as a draw (`GameConfig::max_permanents`,
  register `simulation-limits`).

## Left by engine-fixes-dec23-5 (Dec 23)

- **A choice of objects or players with one possible answer is still asked** (M; harmless, register
  `questions-only-for-a-choice`). An instruction to discard all of some cards no longer asks, but `Game::ask_entities` does with
  one candidate, or when all of them must be chosen (the last Equipment, "sacrifice two lands" with two). Skipping it there
  isn't right for every caller: some read the order of the answer (The Mimeoplasm: the first of the two cards exiled is the
  one copied), and about 90 tests of what's offered look at such a question.
  **Done (engine-fixes-dec24-2, Dec 25):** asked only with two or more possible answers; `Game::ask_objects_in_order` is for the callers for which
  the order matters (The Mimeoplasm asks separately which card to copy).
- **Many copies of a permanent whose type depends on how many objects of a type there are** (S, speed only: "as long as you
  control eight or more creatures, this is a creature" would still take time growing with the cube of their number;
  `layer_independence.rs` is about effects that plainly don't change what the others count). A text search for "as long as
  you control ... is a creature" found no other card than Phoenix Fleet Airship.
- **`RandomAgent` doesn't look at which sets of modes can be paid for together** (S; `agents.rs`: `available` and `combinations`
  of `Decision::ChooseModes`), so it sometimes picks one that can't and the casting is reversed. Changing it changes the
  games of every sweep and seed.
- **A permanent can be counted both for its mana and to be tapped for improvise or convoke when the cost of a spell depends
  on its targets** (S; Bottle-Cap Blast; optimistic, register `castability-is-optimistic`): the spell is listed, then reversed.
- **What isn't tried in full when a spell's cost depends on its targets** (register `unaffordable-choices-arent-offered`; everything
  legal is offered then, so a default answer can be one that can't be paid for): X too high with more choices of targets than
  `target_costs::TRIES` (S to M; Fireball, Crackle with Power, Rolling Thunder with Hinata and six or more creatures with
  different taxes). **Done (engine-fixes-dec24-2, Dec 25):** the evidence Urgent Necropsy asks for by its targets, and activated
  abilities that cost more or less by their targets (Royal Assassin with Kopala, Warden of Waves; `target_costs::Paying`). The list of
  actions still has an ability none of whose targets it can be paid for with (register `castability-is-optimistic`).
- (Done by user-decisions-dec23-d, Dec 24: a Flagbearer among targets chosen "for each player", and for "up to" targets.)
- (Done by the review of user-decisions-dec23-d, Dec 24: a Flagbearer that another player chose as a target counted, Cuombajj Witches; one that's
  legal only with another first target was missed, Gauntlets of Chaos; targets that must go together were offered though no Flagbearer
  goes with them, V.A.T.S., Incriminate.)
- **Aphetto Dredging is listed for a reduction its targets can't have** (S, harmless; `spell_costs::could_target`): with Killian, Ink Duelist
  ("target a creature") and two or three Swamps it's listed, then reversed; its targets are cards in a graveyard. mtg-api drops it.
- **The automatic payment can tap one land too many for hybrid symbols** (S; Kin-Tree Severance with Bayou, Savannah, Scrubland and two Islands
  taps four where three would do). **Done (diff-triage-3, Dec 24):** as few {2/C} symbols as can be are paid with two
  mana, at no higher price (`cheapest` in `mana_abilities.rs`; register `automatic-mana-payment`).

## Left by engine-fixes-dec23-3 (Dec 23)

- Loops of prevention effects whose damage grows take hundreds of rounds to end (28 s in a debug build with four Comeuppances
  a side and a Tomik on each); the result is right.
- The ten cards with "if you cast it any time a sorcery couldn't have been cast" (Armor of Thorns, Grave Servitude, Lightning
  Reflexes, Mystic Veil, Necromancy, Parapet, Relic Ward, Soar, Spider Climb, Ward of Lights) don't ask who cast the spell when
  another player took it; unclear under 307.5a.

## Left by the review of research-settled-1, point 1 (Dec 23)

- **"As ~ enters" instructions no printed card has are followed while the entry is still being worked out** (S). What such an
  effect has players do is recorded and done as the permanent enters (`entry_actions.rs`; register
  `entries-worked-out-before-anything-moves`) for every printed wording: sacrifice, return, exile, discard, mill, remove or
  put counters, turn face down, lose or pay life, an emblem, day and night. "As ~ enters, create a token", "draw a card",
  "you gain N life", "destroy ...", "tap ..." and "shuffle ..." compile too and would happen at once: record them
  (`entry_actions::instruct`) when a card prints one.
- **Two gaps of the replacement comparison's harness, older than the item** (S; `replace_log.rs`). Two records are left "to triage" by its
  random-pool games (`mtg-sim --random-decks --random-pool <the names "mtg-replace-compare pool" writes> --games 200 --seed 11`, logged with
  `MTG_REPLACE_LOG`); neither is a disagreement about the rules. (1) The log gives the reference only the top 10 cards of each library
  (`state_snap`), so Crumbling Sanctuary exiles 10 cards of 18: give it as many as the damage. (2) A permanent that has left but is still named
  by an effect (the regeneration shield of a Masticore) is logged with its last zone, the battlefield, so the reference offers it to be copied
  (Naga Fleshcrafter): log that it's gone.

## Left by the review of user-decisions-dec23-c, chunk 2 (Dec 23-24), none of them the item's

- **"For each Aura and Equipment attached to it" looks only at the battlefield** (S). Stangg, Echo Warrior and Arna Kennerüd,
  Skycaptain create a token copy of each permanent attached to a creature; if the creature died or phased out in response, what
  was attached to it as it last existed there isn't used (CR 608.2h). **Done (diff-triage-3, Dec 24).**
- **Two questions with garbled words** (S, wording only; `prompts.rs`). "You may sacrifice a land. If you do, you P1s may copy Chain of
  Silence ...": in `read_by`, "you" inside an `AsPlayer` is that player, not the one performing the whole instruction. "Pay {1}? If you do,
  you ats the beginning of the next end step, p1 draws a card": a delayed trigger has no player to put before it. The seat property doesn't
  know "P1s" and "p1" as players, so it reports such a game (`mtg-sim --properties --property seat --seed 241223`, games 20 and 52).
  **Done (diff-triage-3, Dec 24):** `performed_by_others` in `prompts.rs`.
- **A hybrid Phyrexian symbol announced as one of its colors is still removed by a reduction of the other** (S, very rare: Tamiyo, Compleated Sage
  {2}{G}{G/U/P}{U}, its {G/U/P} announced as {U}, with two Defilers of Vigor; CR 601.2b). `hybrid-half-for-a-reduction` (decided) has a reduction see
  the half announced; `hold_announced_life` (`cost_rules.rs`) takes only the symbols announced as 2 life out of the cost while it's reduced. The
  brute force of `mixed_costs_against_a_brute_force` allows it too; `costs-diff` over that test's records (engine-fixes-dec23-3's) reports it.
  **Done (diff-triage-3, Dec 24):** `hold_announced` has a reduction see the color announced, and `cost-reduction-order-asked-when-totals-differ` no
  longer says that such a symbol "isn't announced as one color".
- **Three comparisons differ over tests engine-fixes-dec23-3 and -5 added** (S each, the harness only; Dec 24). `costs-diff`, "greatest X
  offered", in 73 casts of `x_is_offered_only_as_far_as_real_targets_let_it_be_paid` (Fireball with Hinata) and
  `x_is_offered_as_far_as_a_flagbearer_can_be_paid_for`: `x_next_spell` (`costs_export.rs`) records what else rules out one more X without
  the last check of the greatest X, whether targets it could have leave a cost that can be paid (`targets_payable` in `casting.rs`), so X +
  1 looks payable. `costs-diff`, "order of reductions", in three costs of `mixed_costs_against_a_brute_force`: the check counts a Phyrexian
  symbol left open as no mana, whatever life it takes, where the engine's automatic payment counts one mana ({B}{B/P}{W/P}{2}{C/W} less
  {W}{B}, {1} and {1}: 0 mana and 4 life, or {C} and 2 life). (That one is fixed by leftovers-dec23-1.) `settle-diff`: a permanent with both a regeneration shield and umbra armor,
  whose controller chose umbra armor (`replacement_choices_for_permanents_destroyed_together_...`): the reference knows only regeneration,
  and `kept_by_replacement` (`settle_diff/known.rs`) explains umbra armor only beside a destruction, not beside its `regenerated`.
  `layers-diff`: a "trample over planeswalkers" counter (`super_adaptoid_gets_a_counter_of_each_trample_variant`): the reference had the
  fifteen keywords of CR 122.1b without their variants. **Done (diff-triage-3 and user-decisions-dec23-d, Dec 24):** the harness fixed for
  the first three, and the layers reference has the variants now (CR 122.1b, 702.1c).

## Left by the review of research-settled-1, point 2 (Dec 23)

- **A player is asked to choose objects when there's only one way to choose them** (S in the engine; it changes the questions agents see and the
  tests that answer one). `Game::ask_entities_together` (`game.rs`; also behind `ask_entities` and `ask_objects`) asks `ChooseEntities` even when as
  many must be chosen as there are: Heart of Yavimaya with one Forest, Lotus Vale with two untapped lands, Mox Diamond's discard with one land card
  in hand, Diabolic Edict on a player with one creature. Register `questions-only-for-a-choice` (decided) has the engine ask nothing with at most
  one option, for every decision: either return the candidates without asking, or make choosing objects an exception in the entry.
  **Done (engine-fixes-dec24-2, Dec 25):** returned without asking (`Game::ask_entities_together`). Nor is it asked how to divide something there's one
  way to divide (`Game::ask_division`), or how much a player without mana pays for assist.
- **The question for Mox Diamond's own effect says "return"** (S, wording only): "Discard a land card? If you do, return Mox Diamond to the
  battlefield." The renderer (`oracle/render/effects.rs`) words a move onto the battlefield as "return" unless it's from a hand or library, and this
  one is from the stack: "put Mox Diamond onto the battlefield". **Done (engine-fixes-dec24-2, Dec 25).**
- **Desertion isn't compared with the replacement reference** (S; `crates/mtg-replace-compare/src/corpus.rs`). Its effect isn't translated, so the 23
  records of the engine's tests with it are skipped: that the card of a spell it counters is a new object rests on the rules and
  tests/cr/r614_006_countered_this_way.rs alone.

## Left by the review of research-settled-1, point 4 (Dec 24), none of them the item's

- **Nobody orders Sword-Point Diplomacy's cards** (S). Ruling (2017-09-29): "each opponent in turn order chooses whether to pay life for one card
  before proceeding to the next card. You choose the order to perform this process for the cards". The opponents are asked card by card, in the order
  the cards were revealed: `per_object_order.rs` asks for the next object only when the process is performed for one object after another, and here
  only the payments are (`simultaneous.rs`, `paid_as_decided`). It changes nothing but what the opponents know as they decide. **Done (engine-fixes-dec24-2, Dec 25):** asked with several
  opponents (`simultaneous::choose_next_to_pay_for`), for Cleansing's lands too.
- **Some instructions to several players are still performed one player after another** (S each): what is nested in another instruction (Step Between
  Worlds' shuffles), each player's search for a number of cards (Scholarship Sponsor, Enigma Ridges) and one player's of every library (Jace, Architect of
  Thought), mill, "discard your hand", the cards "reveal until" exiles, and Natural Balance's lands kept and sacrificed. No printed card was found
  that shows a difference; "each player loses life" is engine-fixes-dec24-1's (its point 3).

## Left by judge-audit-3 (Dec 24)

Two cards whose "for each" parts are still performed one after another, found while making the draws of such parts one
instruction (`simultaneous::combine_draws`, `tests/cr/r121_002a_one_draw_for_each.rs`). Neither is a card of the audit's sample.
- **Mutalith Vortex Beast flips, draws and deals damage opponent by opponent** (S). "Flip a coin for each opponent you have. For each
  flip you win, draw a card. For each flip you lose, this creature deals 3 damage to that player." are three instructions in order
  (CR 608.2c): all the flips, then one draw of that many cards, then the damage. It compiles to a flip for each opponent with the
  draw or the damage at once after it. **Done (engine-fixes-dec24-2, Dec 25):** it compiles to the three instructions.
- **Starving Revenant's "for each card you put on top of your library, you draw a card and you lose 3 life"**: done by deep-review-dec24
  (`for_each_events::each_action_once`), as the user's answer to item 78 has it: all the cards drawn, then all the life lost.

Two errors in Grand Melee, both older than the item, that its review found by reading (neither was played):
- **A turn marker removed while its holder waits to begin a turn takes its stack with it** (S). `trigger_stack` (`multiplayer/grand_melee.rs`)
  also offers the stack of such a marker. If a player then leaves and the marker is removed at once (807.4g), what is on that stack is
  lost, and a state trigger among it never triggers again: its key stays in `state_triggers_active`. No rule was found on what becomes of
  such a stack. **Done (engine-fixes-dec24-2, Dec 25):** such a stack isn't offered (register `grand-melee-no-priority-for-a-waiting-markers-stack`).
- **A player who leaves leaves their abilities behind on the other markers' stacks** (S). `remove_player_objects` (`multiplayer/mod.rs`)
  takes what isn't represented by a card off the current marker's stack only, against 800.4a. **Done (engine-fixes-dec24-2, Dec 25):** off every marker's stack.

## Left by xmage-tests-1 (Dec 24)

- **The number of tokens one effect creates isn't bounded** (S; found by reading `create_tokens`, not played): with thirty Doubling Seasons one token becomes 2^30, which exhausts the memory. Mana made at
  once is bounded since this item's review (`mana-made-at-once-capped`); tokens want the same, with a provisional entry of its own, or a count kept instead of an object for each.
  **Done (engine-fixes-dec25-1, Dec 31):** one creation makes at most 16,384 (`tokens-made-at-once-capped`, provisional; `token_limit.rs`).
- **What triggers when a player activates an ability can't see which mana ability it was** (S-M; 602.2, 605.3): `Event::AbilityActivated` has no ability for one, so "or activate an ability with {X} in its
  activation cost" (Magus Lucea Kane), "if that ability's activation cost contains {X}" (Unbound Flourishing) and "if mana from a Treasure was spent to activate it" (Vazi, Keen Negotiator) never hold.
  XMage's `ManaAbilityActivationTriggersTest` plays the three (still so on Jan 1, xmage-tests-3).
- **What produced a mana is judged as it is when the mana is spent, not as it was when it made the mana** (M; 106.3; Myr Superion's rulings of 2011-06-01): a mana remembers its source by id only
  (`Mana::source`, read in `mana.rs`, `mana_abilities.rs`, `payment_rules.rs` and `kw/cast_history.rs`), so "Spend only mana produced by creatures" and "if mana from a Treasure was spent" go by the source's
  characteristics then, or its last known information. They differ when a face-down creature taps for mana (Cryptolith Rite) and is then turned face up as a land (Zoetic Cavern). The mana would have to
  keep what its source was. XMage's `ManaPoolSourceIsolationTest#test_FaceDownCreatureTurnedFaceUp_StillPaysForMyrSuperion` plays it.
- The failures of XMage's tests beyond the first 1,000 (`fail` in `docs/xmage-tests/index.tsv`), most not looked at yet: `docs/agents/items/outside-sources.md`, "xmage-tests-2".

## Left by the review of user-decisions-dec23-d, points 13, 14, 18 and 25 (Dec 24)

- **The creature Lim-Dûl the Necromancer returns isn't a Zombie as it enters** (S, one card). "If it's a creature, it's a Zombie in addition to its
  other creature types." compiles to a change made once the card is on the battlefield (`conditional_rider` leaves a condition about the
  permanent itself to `conditional_followups`), so Noxious Ghoul doesn't see a Zombie enter. What an effect says a permanent it returns "is"
  applies as the permanent enters (CR 611.2e), as it does for Grave Betrayal and the rest: `Destination::with_mods` needs a condition that
  looks at the permanent as it enters.
  **Done (engine-fixes-dec24-2, Dec 25):** `Destination::with_mods_if`, looked at as the permanent enters (`subtype_gain::lock_as_entered`).

## Left by the review of diff-triage-3 (Dec 24), none of them the item's

- **A mana ability that costs mana pays only where nothing else does** (M; `mana_abilities/filters.rs`: "Planned only when the cost can't be paid without
  one"): Zealous Persecution ({W}{B}) with a Plains, Fetid Heath and Blood Pet sacrifices Blood Pet, though Fetid Heath makes {W}{B} for the Plains'
  {W}. `cheapest` (`mana_abilities.rs`), which compares payments as a whole now, sees only those without such an ability: where the best of them costs
  more than tapped permanents, plan one with a filter too and take it if it doesn't.
  **Done (engine-fixes-dec24-2, Dec 25):** `filters::plan_with_cheaper_filter`.
- **What a permanent does to its controller as it becomes tapped isn't a price of its mana** (S; `self_damage` and `ManaSource::cost_rank` in
  `mana_abilities.rs`): City of Brass ("Whenever this land becomes tapped, it deals 1 damage to you.") pays for Zealous Persecution beside Scrubland and
  Savannah as if it cost nothing. The planner counts only the damage the mana ability itself deals (Caves of Koilos).
  **Done (engine-fixes-dec24-2, Dec 25):** `ManaSource::harm`.
- **Answered by the user, Dec 24 (items/mana-payment-question.md): a creature is sacrificed rather than 1 damage taken.** Disfigure with Caves of Koilos and Blood Pet sacrifices
  Blood Pet, as `automatic-mana-payment` has it ("abilities that deal damage to the player, like a pain land's colored mana, after those that don't").
  Should the damage come before a sacrifice (Treasures apart)?
  **Done (mana-payment-question, Dec 30):** it does, and the player is asked (`mana_abilities/price.rs`, `mana_abilities/payments.rs`).
- **Questions still put clumsily** (S; `prompts.rs`; the game itself is right): Change of Plans ("You may for each of Mistform Wall, you may have it
  phases out."), Stronghold Gambit ("... the least mana value among the creature cards among it among the creature cards among it ..."), Order of
  Succession and Winnowing ("each permanent among it ..."), Obzedat, Ghost Council ("under that player's control" for its owner's).
  **Done (engine-fixes-dec24-2, Dec 25):** `oracle/render/question_terms.rs`.

## Left by the review of cards7-review, part 1 (Dec 24), older than the item; no card has these wordings

Both compile and do the wrong thing. Found by compiling made-up texts (`mtg-tools unsupported --text "..." --type Sorcery --ast`), not played.

- **Who chooses a target inside a delayed instruction** (S). "At the beginning of your next upkeep, gain control of target creature an opponent
  controls." alone has the delayed ability choose it as it's put on the stack (CR 603.3d), but with a sentence after it ("Untap it.") the target is
  the spell's: `delayed_trigger` (`oracle/patterns/triggers_delayed.rs`) captures it, where `oracle/patterns/delayed_grammar.rs`, which reads "the next
  combat phase this turn", gives it to the delayed ability.
- **"That creature" after exiling a card** (S). "Whenever another creature you control enters, you may exile target creature card from a graveyard. If you do,
  that creature gets +1/+1 until end of turn.": the bonus goes to the exiled card. "That creature" is a permanent (CR 109.2), so it's the one that entered, as
  `if_this_way` (`oracle/patterns/conditions_this_way.rs`) now reads it after "if a card is exiled this way".

## Left by the review of engine-fixes-dec24-1 (Dec 24), none of them the item's

- **"If damage would be dealt to you/~, ... instead" is applied for each source** (M). Rulings say once for all the damage dealt at the same time: Force
  Bubble (2004-10-04: "If you take 6 damage at once, it will replace all 6 damage and put 6 counters on it."; damage from several sources at once "gives
  one choice, not one per source") and Pariah (2024-04-12: "You can't divide ... combat damage dealt by multiple creatures simultaneously"). The clean-room
  reference reads it per source too. Cards: Force Bubble, Nefarious Lich, Delaying Shield, Soul Echo, Crumbling Sanctuary, Dralnu, Phytohydra, Lichenthrope,
  Pariah, Pariah's Shield, With Great Power..., Empyrial Archangel, Protector of the Crown, Palisade Giant, Ancient Adamantoise, Saving Grace, Treacherous
  Link, Blood of the Martyr. It shows when Phytohydra has Hardened Scales (4 counters instead of 3) and when two Force Bubbles face two attackers (asked
  twice, and the damage can be split). `tests/rulings/r_p041_shields.rs` and `r_p209_damage.rs` cite those rulings only in part.
  **Done (engine-fixes-dec24-2, Dec 25):** `damage_together.rs`, register `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`. The
  clean-room reference reads it so too now (its reading 32), and `mtg-replace-compare` compares them.
- **Life paid isn't offered to effects that replace losing life** (S; `pay_life` in `actions.rs`, which only looks at Ashiok's effect), though paying life
  is losing it (CR 119.4) and a cost stays paid whatever replaces it (118.11): Enduring Angel when life is paid down to 0, Bloodletter of Aclazotz.
  **Done (engine-fixes-dec24-2, Dec 25):** it is.
- **Rain of Gore looks at what is resolving** (S), so it misses life gained through an effect that a resolved spell left behind (Awe Strike in combat).
  **Done (engine-fixes-dec24-2, Dec 25):** that is right as it was (register `modified-event-caused-only-by-a-resolving-spell-or-ability`, decided:
  combat damage causes that life gain, not a spell or ability). What it did miss is life gained by a mana ability (Pristine Talisman), fixed
  (deep-review-dec24's `event_causes.rs`).
- **`players_win` clears `losing_simultaneously`** even inside an outer `begin_losing_together` (S; found by reading, no failing case).
  **Done (engine-fixes-dec24-2, Dec 25):** it's restored.
- If The Mindskinner or Hostility becomes comparable, the test of the wording in `mtg-replace-compare/src/translate.rs` needs "a source you control" and "a spell
  you control".
  **Done (replace-ref-614-16, Dec 31):** by the words (`ast::prevent_each`), and both are compared.
- **Questions still put clumsily** (S; the game itself is right): Mizzix, Replica Rider ("The permanent cards among it gains haste"), Winnowing ("among each
  permanent chosen this way").
  **Done (engine-fixes-dec24-2, Dec 25).**
- Idea: a nightly property "the same damage in two orders" for `mtg-sim --properties`. The review ran it on 17,213 boards; two cases differ for which no
  rule gives an order (register: `replacing-instructions-run-as-the-effect-applies`). Not done by engine-fixes-dec24-2 (see its section).

## Left by the review of user-decisions-dec23-d, points 21, 22, 24, 27, 28 and 31 (Dec 24), not the item's

- **Hundreds of token copies of an Equipment or a lord take minutes** (M; `depends_on` and `pick_next_effect` in `layers.rs`, `layer_independence.rs`).
  The sweep stops game 1 of Primal Vigor as a hang on turn 21 (`mtg-sim --every-card --from 21111 --count 1 --game 1 --max-turns 30 --log`, in a pool of
  33,038 cards), so the card isn't verified (`fuzz-clean`). With eight Primal Vigors on the battlefield each activation of Chrome Dome creates 256 copies of
  Leather Armor, and as each of the second 256 enters, the whole board's characteristics are worked out, in time growing with the cube of the copies (each
  time an effect of a layer is picked, the objects each effect applies to are listed again). `Filter::Other`, `Filter::Attached` and
  `Filter::AttachedToSource` look at no characteristic, so `layer_independence.rs` can say so. Tried: not enough. It settles layer 7c ("equipped creature gets
  +0/+1", "other artifact creatures you control get +1/+0"), but "and has ward {1}" (layer 6) looks at abilities, which its copies give too, though an
  unattached one gives them to nothing. What's left: keep those lists from one pick to the next while no effect applied has touched an object.
  (Dec 25, the review of rulesguru-rg08: swept again, the card has another index in the pool and so other games, which are clean, so it's verified now.
  The cause was still there: with four, five, six and seven Primal Vigors the second activation took 0.6, 3.3, 20 and 168 s in a dev build.)
  **Done (engine-fixes-dec24-2, Dec 25):** giving abilities is told apart from taking them away, so none of the copies' effects depends on another;
  each effect keeps what it's judged by and what it changes, the lists are kept from pick to pick, and "enchanted/equipped ..." looks at one object.
  Both games of Primal Vigor end, in seconds, and with seven of them both activations take 12 s in a dev build. Test:
  `tests/cr/r613_008_many_copies.rs`.

## Left by the review of rulesguru-rg07 (Dec 24), older than the item

- **A spell with delve whose additional cost takes both a creature and a creature card may be offered, but its automatic payment
  fails** (S; no printed card has all three). Repro (a custom sorcery, 3 life): "Delve / As an additional cost to cast this spell,
  sacrifice a creature and exile a creature card from your graveyard." for {5}{R}{R/P}, with Wastes, Blood Pet, Basal Thrull, Nykthos,
  Shrine to Nyx and Phyrexian Altar on the battlefield and Grizzly Bears and two Forests in the graveyard. It can be cast (2 life; {R}
  from Blood Pet sacrificed to the Altar, whose card and the Forests are delved; {C}{C}; Basal Thrull sacrificed, the Bears exiled),
  but the payment sacrifices both creatures for mana, so the cast is reversed (CR 601.2h). With either part of the additional cost
  alone, or for {3}{R}, it's paid.
- **Whether the life several players pay for one Cleansing is one event** (a question first). "For each land, destroy that land unless
  any player pays 1 life.": each player pays as they decide to (`simultaneous::paid_as_decided`, as Whirlwind Denial's ruling has it for
  mana), but what they paid is checked for triggers once, after the last of them, as one event: Ob Nixilis, Captive Kingpin triggers
  once for two opponents' payments. Paid one after another, they'd be events of their own (CR 603.2c); no ruling speaks of life. No test
  pins it.

## Left by the review of cards7-statics (Dec 24), not the item's

- **Thousands of tokens at once take minutes, without a lord too** (M; with "Hundreds of token copies" above): N Academy Manufactors make 3^N tokens of one Treasure, and the time
  grows with about the square of the tokens (a dev build: 243 tokens 1 s, 729 7 s, 2,187 63 s), as the board's characteristics are worked out again for each that
  enters. A random game with decks of Quark, Humble Proprietor (a Treasure each upkeep), Academy Manufactor and Mirrormind Crown (which copies the Manufactor)
  stops as a hang with seven of them, 2,187 tokens, on a board that has 150 already. The number of tokens is right.
  **Done (engine-fixes-dec25-1, Dec 31):** tokens that are alike are worked out once (`alike_tokens.rs`) unless an effect modifies how they enter, and the
  time grows with their number: 2,187 in 48 ms, 1.6 s before (a release build; docs/BENCHMARKS.md). Still worked out one by one: tokens that an effect
  does something to as they enter (tapped by Authority of the Consuls, a counter from Renata), those with a choice to make, and more than 16 kinds at once.

## Left by rulesguru-rg08 (Dec 25)

- **A player or creature chosen twice by a triggered ability for another ability to refer to** (S; depends on the provisional
  `the-chosen-name-is-any-name-chosen`). Stalking Leonin ("When this creature enters, secretly choose an opponent." / "... if it's
  controlled by the chosen player"), Imprison This Insolent Wretch and Zenos yae Galvus ("When the chosen creature leaves the
  battlefield") with Yarok, the Desecrated: by that reading each choice counts, but only a card name chosen again is kept beside the
  earlier one (`Choices::card_names`); of these the latest replaces it. The judge's answer the register entry quotes gives a reason
  that isn't about names ("The names are not used for the value of a (numeric) variable, so they are used separately").
- **The prompt for a token's ability that names the card that made it** (XS, the text only). Rekindling Phoenix's Elemental asks for
  a "target card named Elemental Token": the ability's text has "named ~" for the card's name, and `prompts::named` puts the name of
  the ability's source for every "~". The candidates are right. Ozox, the Clattering King's Jumblebones is the only other card.
- **Tokens created as a cost are doubled** (XS). An opponent's Doubling Season (or Parallel Lives) has Varchild's War-Riders'
  cumulative upkeep create twice as many Survivors, though "an effect" doesn't create them: a cost does (614.16, and Gather
  Specimens' ruling of 2008-10-01). `ReplEvent::CreateTokens` doesn't say how the tokens come to be created, as
  `ReplEvent::AddCounters` does (`CounterOrigin`), nor does the replacement reference. The only such cost.
  **Done (replace-ref-614-16, Dec 31), but the War-Riders were right:** `ReplEvent::CreateTokens::by_effect` and
  `ReplacementEvent::CreateTokensByEffect` say it, as the replacement reference does. A cost a resolving ability asks for, a cumulative upkeep's
  among them, is part of its effect, though (register `a-cost-a-resolving-ability-asks-for-is-part-of-its-effect`), so Doubling Season
  applies to the Survivors; it doesn't to tokens created as the cost of a spell or an activated ability, which no card legal in some
  format has (`tests/cr/r614_016_tokens_created_as_a_cost.rs`).

## Left by xmage-tests-2 (Dec 25; its review), older than the item

- **A card another effect exiles from exile isn't found by the rest of the effect that moved it** (S). The Creation of Avacyn's third chapter
  against Containment Priest: "You may put the exiled card onto the battlefield if it's a creature card. If you don't put it onto the battlefield, put
  it into its owner's hand." The Priest exiles the creature card instead; it becomes a new object in exile (CR 406.7) that the rest of the effect
  can find (CR 400.7j), wasn't put onto the battlefield, and so should go to its owner's hand. Ours stays in exile: the instruction looks among the cards
  linked to the Saga (`oracle/patterns/conditions_this_way.rs`, `the_rest`), and the new object isn't one of them.

## Left by the review of engine-fixes-dec24-2, chunk 1 (Dec 25), older than the item

- **A layer applies at most 10,000 effects** (S; found by reading `Game::apply_layer` in `layers.rs`, not played: working out such a board takes
  minutes). The loop stops there without a word, so with more static abilities than that working in one layer the rest do nothing.
- **The costs reference tells "activate only once each turn" apart by the ability and the object it came from** (XS; clean-room: its reading 23 and
  `ActivatedAbility::key`). The same creature's ability, acquired again by copying it once more, is a new one that can be activated again (rulings on
  Volrath, the Shapestealer, 2019-08-23, and Lazav, the Multifarious, 2018-10-05), as the engine has it
  (`volrath_can_use_a_power_up_ability_again_after_copying_again` in `tests/rulings/r_p022_volrath.rs`). No comparison has met the case.
  **Done (engine-fixes-dec24-2, Dec 25):** reading 23 and the documentation of `ActivatedAbility::key` say that a key also tells acquisitions of the
  same ability apart, with three tests in the crate. The key is supplied by the caller, and `mtg-tools costs-diff` compares no activation limits, so
  nothing else changed.

## Left by engine-fixes-dec24-2 (Dec 25)

- **The nightly property "the same damage in two orders"** isn't written (M; an idea of the review of engine-fixes-dec24-1). Two orders of one batch lead
  to the same questions in another order, and about parts made in another order, so the players' answers have to be matched by what each question is
  about, not by its place; without that most differences are the answers'. `mtg-replace-compare`'s scenarios for damage from several sources and
  `tests/cr/r616_001_all_the_damage_dealt_at_once.rs` cover what the change of point 18 touched. **Done for boards at random (review of
  engine-fixes-dec24-2, chunk 3, Dec 25):** `mtg-replace-compare damage <from> <count> --orders` (`crates/mtg-replace-compare/src/damage.rs`) deals the
  same damage in three orders, each time in every way the players can choose, and compares all it can come to, so that no answers have to be matched;
  `scripts/replace_compare.sh` runs it weekly, and `cargo test` on 200 boards. The batches of real games aren't tried.
- **Paying life isn't losing life to the replacement reference** (S, a question for its clean-room author; `Event::PayLife` and `Pattern::LoseLife` in
  `crates/mtg-replace-ref`). By CR 119.4 a player who pays life loses it, so Bloodletter of Aclazotz and Enduring Angel apply, as in the engine since
  Dec 25. The comparison leaves such a loss out of the events it compares. **Done (engine-fixes-dec24-2, Dec 25):** the reference's reading 33; the
  comparison gives it the payments and compares the losses. (Enduring Angel's condition isn't in the reference's model: engine tests only.)
- **A redirection of the next N damage from several sources isn't replayed** (S, `mtg-replace-compare` only): the engine asks the damaged creature's
  controller to order the damage (`prevention::order_for_shields`), the reference how much of each source's damage is redirected, and the answers aren't
  matched, so six Warrior en-Kor shields and three attackers are reported as "decision: reference only: ShieldAmount" though the events agree
  (`mtg-sim --random-decks --games 150 --seed 991`). **Done (review of engine-fixes-dec24-2, chunk 3, Dec 25):** how much of each source's damage
  ours redirected answers the reference (scenarios `three_en_kor_shields_and_three_blockers` and `six_en_kor_shields_and_three_blockers`).
- **A shield's player chooses too early which damage it prevents, and can only put two sources' damage in order** (M; found by the review of
  engine-fixes-dec24-2, chunk 3, with `mtg-replace-compare damage`). CR 615.7: "the player or the controller of the permanent chooses which damage the
  shield prevents", 1 damage at a time.
  - If two creatures deal a player with a shield of 4 damage 2 and 4, the player may have 1 of the one and 3 of the other prevented, as the reference lets
    them; ours asks for an order (`prevention::order_of_damage`), and all of the first one's damage is prevented first. Likewise two activations of
    Warrior en-Kor can't have 1 damage of each source dealt to another creature. It matters where it matters how much each deals: two commanders that have
    dealt 19 combat damage each (704.6c), one of the two with infect. `--all-choices` leaves these out (`Way::divides`).
  - A division among several recipients (Harm's Way, Divine Deflection; register `shield-divided-among-recipients`) is asked for before anyone chooses
    which effects come first, and only if the shield isn't enough for the damage as it is then. If its player then has a shield counter prevent one
    creature's damage first, that creature's part stays unused though others are still dealt damage; and if Dictate of the Twin Gods doubles the damage
    first, whoever's damage is looked at first gets all of the shield. `--orders -v` and `--all-choices -v` show such boards as "A SHARED SHIELD"
    (`damage 2103551 1 --orders -v`: Mjölnir, Hammer of Thor and Divine Deflection).
  - To do it right the amounts have to be asked for as the shield is applied, when what other effects made of the damage is known: `damage_together.rs`
    takes one source's damage, and one recipient's, to its end before the next one's.
- **What's announced as a spell is cast is asked for with one possible answer too** (S in the engine, but many tests look at these questions; harmless,
  register `questions-only-for-a-choice`): the only legal target, the only mode that can be chosen, an X that can only be 0, an optional cost or a splice
  the spell can't be paid for without (`min` 1), and of the permanents to choose for emerge, offering or harmonize the only one that leaves a cost that can
  be paid. They're a little different: what the spell couldn't be paid for with isn't offered, but may be answered (another target or creature, or none),
  and then the casting is reversed (601.2h, 734.1; `unaffordable-choices-arent-offered`).
- **"If a source would deal damage to ..., instead ..." reads as "If damage would be dealt to ..."** (S; both compile to a source that is anything, and
  `damage_together::extent` goes by it). No printed card with an "instead" is worded so, and
  `the_wording_decides_whether_an_effect_applies_once_or_for_each_source` fails if one appears. Likewise "If a spell would deal damage to you or another
  permanent you control, prevent that damage" (Rem Karolus, Stalwart Slayer) compiles like "Prevent all damage that would be dealt to you by spells" and
  is for all of it, which would matter only if two spells dealt damage at the same time.
- **What follows damage prevented in two lots happens once** (XS; the review of chunk 3): if a player has Vigor's effect prevent what a creature with
  Pariah on it is dealt itself, and then what Pariah has dealt to it instead of to them, the counters for both lots are put at once (`prevention_followups`
  are merged by effect and recipient over a batch of damage), so Hardened Scales adds one. (Phytohydra's effect, which isn't a prevention, isn't applied
  to the second lot: 614.5, deep-review-dec30.)
- **Zur's Weirding's question doesn't name the card** (XS; wording only): "Pay 2 life? If you do, put it into its owner's graveyard", "it" being the card
  the player who would draw has revealed.
- **A slow game of the every-card sweep** (S; older): Battletide Alchemist's game 0 (`mtg-sim --every-card --from 2264 --count 1 --game 0`) has hundreds of
  Troubling Tribbles tokens with the ability Resplendent Mentor gives them, and was stopped after 60 s on turn 27, on a machine busy with other builds.
  The time goes to the legal actions, the loop fingerprint and the layers, about a quarter each.

## Left by engine-fixes-dec24-2, chunk 2 (costs), and its review (Dec 25)

All S, and older than the item.

- **A mana ability's amount that depends on the characteristics of a creature that counts the zone a spell is cast from** (Vhal, Candlekeep Researcher
  with a toughness set by the cards in a graveyard) still counts the card while castability is judged: the layers know no card about to be cast. The cast
  is then reversed (`castability-is-optimistic`). The same for Mul Daya Channelers' mana ability while the land card on top of the library is itself
  what's cast (Zoetic Cavern face down, with Future Sight). `card_gone::CardGone` has what the permanents are without the card, but
  `can_begin_cast_checking` (`casting.rs`) asks it only when the game as it is says no: a card can be cast if either says so.
- **A cost with improvise and mana of any type** (a monocolored hybrid symbol under "mana of any type can be spent"): the symbol becomes one paid with any
  one mana, so its {2} isn't offered to improvise, delve or assist. Only a missing way to pay, where every land already pays with one mana.
- **Mana abilities the payment still never activates:** those that reveal cards (Metalworker, Sacellum Godspeaker). (Cryptex's, which collects
  evidence, is activated since property-tests-3, Dec 25.)
- **A keyword granted with "a cost equal to its mana cost reduced by {3}" has one cost** (XS; `layers::own_cost_keyword`; from the review, like the
  points below). Of a mana cost with monocolored hybrid symbols of several colors the reduction can leave several: Monastery Messenger
  ({2/U}{2/R}{2/W}) cast for the evoke cost Flamekin Village Square (a plane) gives it costs {1}{W}, not {1}{U} or {1}{R} if its controller would
  rather. Foretell, plot, unlocking a Room and Flash try each (`hybrid_halves::generic_reduced`). The only other such card is Aminatou, Veil Piercer,
  and no enchantment has such symbols.
- **What tapping costs isn't counted everywhere in the price of an automatic payment** (XS; `ManaSource::harm`, `automatic-mana-payment`): not for a
  permanent tapped for the cost of another's mana ability (Springleaf Drum tapping an artifact creature under Haunting Wind), and not where the player
  may pay to prevent it (Seizures).
- **An amount of mana that grows as mana abilities are activated is counted as the board stands** (S; the review): Deathbloom Ritualist ("Add X mana of any
  one color, where X is the number of creature cards in your graveyard.") makes one more after a Blood Pet is sacrificed for {B}, so Gurmag Angler, cast
  from the graveyard with Gisa and Geralf beside a Grizzly Bears there, could be paid for with two Wastes and delve. It isn't offered; a player who
  sacrifices the Pet with priority first can cast it. (An amount that gets smaller is made first: `Planner::in_order`.)
- **A permanent sacrificed for mana isn't among the cards then exiled to forage** (XS; Thornvault Forager's mana ability with two other cards in the
  graveyard and Blood Pet), so such a payment isn't found, or a Food is sacrificed for it.
- **By default, delve, convoke and improvise are used only when mana can't pay at any price** (policy, for item mana-payment-question, whose point 3 names
  them; `default-cost-helpers`: "none if the mana can be paid otherwise"). Stoke the Flames with two Mountains, Mana Confluence, Lotus Petal and two
  Goblin Pikers costs a life and the Petal, though tapping the two Goblins costs nothing; Hooting Mandrills with four cards in the graveyard likewise.
  A player who answers the question ("Tap creatures to convoke") pays as they like.
  **Done (mana-payment-question, Dec 30):** they're used where that costs less (`price::at_the_least`).
- **Two such keywords that must each leave something for mana** (XS; the review; `kw::settle_payment`): a spell with several of convoke, improvise, delve
  and assist is paid for with them one after another, each judged as if there were no others, in the first order that works (`default-cost-helpers`).
  Stoke the Flames with Inspiring Statuary ("Nonartifact spells you cast have improvise."), Grizzly Bears, Birds of Paradise and Mox Ruby can be paid for
  only with the Statuary and the Bears tapped for the {2}, and the Birds and the Mox for {R}{R}; by default convoke taps the Birds too, or improvise the
  Mox, and the cast is reversed. A player who chooses what to tap can cast it. The general way is to plan such a payment with the creatures, artifacts
  and cards as sources beside the mana abilities (item mana-payment-question).
  **Done (the review of property-tests-3's merge, Dec 26):** if none of the orders works so, each counts on those after it
  (`kw::left_by_those_after`; test: `improvise_and_convoke_each_leave_what_the_mana_needs` in `tests/cr/property_tests_3_merge.rs`).

## Left by the review of property-tests-3's merge with engine-fixes-dec24-2 (Dec 26), all older

- **What lets mana of any type be spent on some spells can be sacrificed for that mana** (S; `cost_rules.rs`, `spend_any_type`): Vizier of the
  Menagerie ("You can spend mana of any type to cast creature spells.") changes the symbols of the total cost before mana abilities are activated,
  so with Ashnod's Altar its own {C}{C} pays for Llanowar Elves, though the permission is gone by then (601.2g-h, 611.3b). What lets mana be spent
  as though it were mana of any color is kept (`SpendContext::any_color_by`, `payment_rules::permitting`).
- **Of several permissions to pay otherwise, the payment keeps each or uses none** (XS; `mana_abilities::plan_by_payer`): with K'rrik, Son of
  Yawgmoth and Chromatic Orrery, a payment that needs Orrery's permission and K'rrik sacrificed to Ashnod's Altar isn't found.
- **Life gained for a cost from a life total below 0** (XS; `payable_life`): with Platinum Angel at -3 life and two Pristine Talismans, a
  {2}{B/P} spell is offered, as the 2 life they gain is counted from 0, and the cast reversed (119.4).
- **A card another player owns, cast as though it had flash by its own text** (S; `layers.rs`, where `flash_permissions` are collected):
  "You may cast this spell as though it had flash if ..." is recorded for the card's owner, and its condition judged for them, so P0 can't cast
  P1's Timely Ward that Gonti, Lord of Luxury exiled at P0's own commander on P1's turn, nor Illusion Spinners with a Faerie of P0's. "You" is
  the player who's attempting to cast it (109.5, 113.6e). Its fix must record the caster too (`could_target` takes them from the permission's
  context). (Found reviewing property-tests-3.)

## Left by engine-fixes-dec23-6 (Dec 24)

- **Break Out leaves a creature card Containment Priest exiles in exile** (S; `oracle/patterns/conditions_this_way.rs`,
  `if_you_do_after_conditional_may`): "If you didn't put the revealed card onto the battlefield this way, put it into your hand" asks, by
  `put-a-card-this-way-asks-where-it-went`, whether it got there; it didn't, and the effect can find the card in exile (400.7j), so it would go
  to the hand. The pattern reads only "a card", and `Var(0)` holds only what got onto the battlefield.
- **Indominus Rex knows the card Library of Leng puts on top** (S; `entry_actions.rs`, `discarded`): the cards it discards as it enters are moved
  with it, after its counters were counted, so a creature card with flying put on top of the library gives it a flying counter though its
  characteristics are undefined (701.9c).
- **Captain Howler, Sea Scourge does nothing when you discard** (S; older; `oracle/patterns/value_results.rs`): "Whenever you discard one or more
  cards, target creature gets +2/+0 until end of turn for each card discarded this way" counts `discard_rules::DISCARDED`, which only an effect or
  a cost sets, not the cards the ability triggered on.
- **Library of Leng is offered for "You may discard a card. If you do, ..."** (S; older): that discard is a cost paid as the spell or ability
  resolves (118.12), as in "unless you discard a card", for which it isn't (`SpecialState::cost_discards`; its ruling: "costs aren't effects").
  **By Wizards' answer this one is right and "unless" isn't (replace-ref-614-16, Dec 31); a question for the user.** Matt Tabak of Wizards,
  Jan 29, 2026, on Lorehold, the Historian: such a discard is a cost, and part of the effect too (register
  `a-cost-a-resolving-ability-asks-for-is-part-of-its-effect`), and the two wordings mean the same (118.12a). So it should be offered for every
  discard a resolving spell or ability asks for: about 85 cards with "unless", "Ward—Discard a card", echo, Vexing Sphinx's upkeep, or an "If you
  do" that is a choice or comes with mana (Highway Robbery, Conspiracy Theorist). Not changed, since the user's decision of Dec 24 has "An effect"
  (Library of Leng) not take in costs (`modified-event-caused-only-by-a-resolving-spell-or-ability`). The switch is in `casting.rs`
  (`discard_for_cost`: count `SpecialState::cost_discards` only where `Ctx::cost_is_part_of_an_effect` is false), with 701.9c for a cost that asks
  for a characteristic (Hidden Horror's "a creature card": put on top unrevealed, the card doesn't pay it), and the test that has today's reading,
  `discarding_to_pay_a_cost_as_an_ability_resolves_isnt_caused_by_an_effect`.
- **Over the Top still takes 0.6 s to compile in a debug build** (S, speed only; Morphic Tide 2.8 s -> 0.3 s): the patterns that split a clause at
  ", " and " and " try each part with and without the comma left at its end. Refusing clauses that end with a comma halves it, but Warren
  Weirding ("creates two 1/1 black Goblin Rogue creature tokens, and those tokens gain haste") needs one.
- **The payment sacrifices a permanent though several mana abilities that cost mana would do without it** (S-M; older; policy,
  `automatic-mana-payment`; `filters::plan_with_cheaper_filter`): several of them are only planned when nothing else pays, or one of them with
  whatever the rest takes. {U}{R}{1} with a Mountain, Izzet and Golgari Signet, Ashnod's Altar and Memnite sacrifices the Memnite. (Where several
  are planned, nothing is taken unless it has to be. One of them alone is used where that costs less, since engine-fixes-dec24-2, Dec 25: {3} with
  two Mountains, Izzet Signet and Skirk Prospector no longer sacrifices the Prospector.)
  **Done (mana-payment-question, Dec 30):** several are planned too where that costs less.
- **Life paid for mana counts as gone with Ashiok, Wicked Manipulator.** **Fixed (property-tests-3, Dec 25):** "If you would pay life while your
  library has at least that many cards in it, exile that many cards from the top of your library instead." So at 1 life two Mana Confluences pay
  for Night's Whisper (119.4), and Bitter Triumph isn't listed at 3 life with two Caves of Koilos, whose damage leaves 2
  (`tests/cr/property_tests_3.rs`, `life_paid_for_mana_isnt_gone_with_ashiok_but_damage_is`).
- **What replaces losing the life paid for mana isn't counted** (119.4; since engine-fixes-dec24-2, Dec 25): with Enduring Angel at 1 life the first of two
  Confluences makes the total 3, so both can be activated by hand, but no payment plans them. The other way, an opponent of Bloodletter of Aclazotz
  with 2 life has none left for the second in its controller's turn, but the payment is planned and the cast reversed (`castability-is-optimistic`).
- **A payment that takes many objects for mana that depends on them is planned slowly** (S, speed only; older; `mana_abilities.rs`,
  `fewer_objects`): it's planned again without each of them in turn. {50} with Squandered Resources and 27 lands takes 1.1 s in a debug build,
  {80} with 42 lands 9 s. Lands alike needn't each be left out. (Only as it's paid, since engine-fixes-dec24-2, not as it's offered.)
- **The greatest X offered counts a permanent both for its mana and tapped for convoke or improvise** (S-M; older; policy, `default-numbers`;
  `kw::payable_otherwise`): Chord of Calling with three Forests and three Llanowar Elves is offered 0 to 6 (3 is the most), Whir of Invention
  with three Islands, Sol Ring and Mind Stone 0 to 5 (3), Universal Surveillance with three Islands and Chromatic Orrery 0 to 6 (5). (The
  default is the greatest that can be paid for since engine-fixes-dec24-2 and property-tests-3, Dec 25: 3, 3 and 5; `default_x::greatest_paid` with
  `Game::spendable_with_x`, which pays on a copy of the game.) For a spell whose total cost is known, the planner could judge it exactly:
  with k of its mana replaced by a cost part that taps k untapped permanents (`CostPart::TapUntapped`; for convoke, by the colors they pay).
  That could replace convoke's `sets`, too, and the `counted_twice()` exceptions of the convoke, improvise and delve tests on small boards.
- **North Star doesn't let other mana pay for "Spend only black mana on X"** (S; older; `cast_rules.rs`, `use_spend_permission`): "For one spell
  this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost" changes the symbols of Consume Spirit's {X}{1}{B}
  only, so X still takes black mana (609.4b). The other permissions do (`Game::spent_as_any_color`).
- **What a cost needs isn't kept from mana abilities that remove counters** (S; older; `cost_needs.rs`): Tayam, Luminous Enigma's ability
  ("{3}, Remove three counters from among creatures you control") is listed with a Workhorse that has four +1/+1 counters and no other mana,
  though the {3} takes three of them. The greatest X offered, and the default, count such mana too.
- **A counter that a mana ability puts on a permanent isn't seen as the one a cost removes** (S; found by property-tests-3, Dec 25;
  `casting.rs`, `can_pay_cost_optimistic_spending`): By Gnome Means ("{1}{W}, Remove a counter from a permanent you control") can be paid
  for with a Plains and Exploding Barrel ("{T}: Add one mana of any color. Put a pressure counter on this artifact.") that has no counter
  yet (601.2g-h, 602.2b), but isn't listed until the Barrel has been tapped for mana with priority.
- **A creature tapped for convoke isn't seen as the tapped creature web-slinging returns** (S; older; `cost_rules.rs`, `OfTapped`): once Wand of
  the Worldsoul has given it convoke, Spider-Man, Web-Slinger (web-slinging {W}) can be cast with only Savannah Lions, tapped for the {W} and
  returned (601.2h, 702.51a, 702.188a), but isn't listed: only what a mana ability taps is counted. So with improvise and an artifact creature.
- **A creature whose mana ability makes no mana now isn't tapped for web-slinging** (S; found by property-tests-3, Dec 25;
  `mana_abilities.rs`, `sources_inner`): Rofellos, Llanowar Emissary ("{T}: Add {G} for each Forest you control.") can be tapped as the
  cost is paid with no Forest there too (605.2, 605.3a) and then returned, but sources that make nothing are left out.
- **Creatures tapped for Halo Fountain or web-slinging whose mana ability costs mana** (S; found by property-tests-3, Dec 25;
  `mana_abilities/filters.rs`, `tapping_at_first`; `cost_rules.rs`, `tap_for_mana_first`): one whose {U} only another ability that costs
  mana makes isn't tapped first (Apprentice Wizard, "{U}, {T}: Add {C}{C}{C}.", with Shimmering Grotto and a Swamp). And where two creatures
  are needed ("{W}{W}, {T}, Untap two tapped creatures you control: Draw a card."), they're tapped one after the other: by default Birds of
  Paradise makes {W}, not the {G} for Ceta Disciple ("{G}, {T}: Add one mana of any color."), and the attempt is reversed.
- **Mana abilities that cost energy are never planned.** **Fixed (property-tests-3, Dec 25):** Aether Hub, Servant of the Conduit, Solar
  Transformer and Conversion Apparatus pay while the player has the energy, less what the rest of the cost pays (Demon of Dark Schemes'
  "{2}{B}, Pay {E}{E}{E}{E}"): `ManaSource::energy`, `SpendContext::energy_kept`; tests in `tests/cr/property_tests_3_payments.rs` and
  `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs`.

## Left by the review of xmage-tests-2, part 2 (Dec 25): two rare points about draws

- **Scion of Halaster between two Notion Thieves** (XS): with a Notion Thief on each side, a player's Scion ability is lost if the opponent's Thief applies first.
- **Reed Richards's first draw dredged** (XS; a judgment call without a register entry): if the draw-step draw he would replace is dredged instead, later draws that turn give one card, not four.

## Left by the review of cards7-trek (Dec 25), not the item's

- **A card with morph or disguise isn't offered face down while an effect that has its player pay for it resolves** (M; `resolution_alternative_costs` in
  `casting.rs` keeps `CastMethod::Alternative` and `Keyword`, not `FaceDown`). "You may cast that card." without "without paying its mana cost" (Chandra, Torch
  of Defiance's first +1 with Exalted Angel; 38 cards cast a card for its costs during a resolution) lets its controller pay an alternative cost: Chandra's
  ruling "You may pay alternative costs such as emerge", and casting a card face down is one (CR 702.37c, 118.9). For the fix: where the effect asks for a
  quality of the spell, it's the face-down spell's (601.3e: a colorless 2/2 creature spell with no name and no mana cost), and whether a land card may be cast
  is asked of each way to cast it (Zoetic Cavern and Branch of Vitu-Ghazi are land cards that can be cast face down), as `could_cast_face_during_resolution`
  now does for the face as a whole.
- **"The chosen cards" read by older rules as all the exiled cards** (S; no printed card). After "for each opponent, choose a land card that player owns
  exiled this way", the sentences "Put those cards onto the battlefield", "You may play those cards" and "If you do, draw a card" are about every card
  exiled: the choice is kept only by the pattern of Ensign Pavel Chekov (`choose_for_each_opponent` in `oracle/patterns/trek_7.rs`); an older one
  (`oracle/patterns/zone_move_grammar.rs`) reads the choice and drops it.
- **Questions put clumsily** (S; the game itself is right): with two Scottys the two beam me up abilities of a card are two options with the same words; a land
  card put onto the battlefield from the library is asked about as "You may return ... to the battlefield tapped" (Commander Spock); a prompt to cast an
  adventurer card names the card though only its Adventure could be cast; Commander Spock asks whether to put Dryad Arbor onto the battlefield under
  Grafdigger's Cage (it stays on top and is drawn, whatever the answer).
- **The legend rule's choice hides a loop from the loop watch** (S; belongs to the loops work the user set aside, `verification-plan.md`). A player controls
  two Borg Queens, Perfection Manifest that an opponent owns: the legend rule puts one into the opponent's graveyard, and the other one's trigger has to
  assimilate it from there, forever (104.4b, 733.4: a draw, when no other creature card is there to be chosen). `game_end.rs` (`note_decision`) lets a choice of
  targets that are alike count as mandatory, but not the choice of which of two identical permanents to keep, so the game goes on to the action limit
  (`mtg-sim --every-card --from 3234 --count 1 --game 0 --max-turns 30`: over 60 s, so the sweep reports it as slow). Older than the item: the sweep's
  decks change with the card pool, and this one now has the Queen on both sides with nothing else to assimilate. The same with two legendary creatures
  that have undying and can't get its counter (Hancock, Ghoulish Mayor beside an opponent's Halving Season in rulesguru-6's sweep; Solemnity would do it too).

## Left by deep-review-dec25-2 (Dec 25)

- **Counters that go with a copy effect and depend on what is copied aren't compared with the reference** (S; the comparison's, not the engine's): the
  reference's input has a fixed number and kind, so groups with Spark Double, Moritte of the Frost, Dominion Saboteur or Undercover Operative are counted as
  skipped (`crates/mtg-replace-compare/README.md`). The number for the choice made could be taken from the log once the copy is chosen.

## Left by mana-payment-question (Dec 30, reviewed Jan 1)

- **What convoke, improvise and delve pay is settled before the payments are offered** (S-M): the player is asked first what to tap or exile, then which
  payment is made of the rest. One question with both ("tap Goblin Piker" beside "1 life for Mana Confluence") would need creatures, artifacts and
  cards as sources beside the mana abilities. (Delve asks the other way round where a payment is offered that exiles the card of a permanent sacrificed
  for its own mana, as that has to be there first.)
- **Of 5,000 random small boards with a mana ability that costs mana, or a card fed to delve or to another part of the cost, about one has a default that
  gives up more than it needs, or doesn't offer a cost that can be paid** (S each; `MTG_FED_SEED=<seed> MTG_FED_BOARDS=1` with
  `tests/cr/r601_002g_filters_and_fed_cards_on_small_boards.rs`). Most have a Nykthos, Shrine to Nyx, which counts a permanent that's then sacrificed for
  its mana (seeds 635, 13893, 20691, 23363, 29462; not offered: 105217). Seed 14339: eight mana only with Golgari Signet, Guild Globe and the card of
  Skull of Ramos for delve isn't offered.
  (`cheapest` in `mana_abilities.rs` looks for a cheaper payment by leaving out one source at a time, so one that changes two things at once can be
  missed; where the player is asked, the payments offered are sorted again, so the cheaper comes first if it's among them.)
- **Damage that a shield prevents counts where the rest of the cost takes the last of the player's life** (XS; `life_changes` in `mana_abilities.rs`): a spell
  for {B} and "pay 2 life" isn't offered at 2 life with Caves of Koilos and "Prevent the next 2 damage that would be dealt to you this turn.", though it can
  be cast (one of 10,000 random boards, `MTG_SAYS_SEED=100668 MTG_SAYS_BOARDS=1` with `tests/cr/r601_002g_a_payment_costs_what_it_says.rs`). Such a shield
  is there for one of the mana abilities only, so the planner counts on it for none; before, it counted on it for each.
- **What comes later of a mana ability isn't a price everywhere** (XS each; `mana_abilities/later.rs`): not for a permanent tapped for another's cost
  (Springleaf Drum tapping a creature with Brink of Disaster, "When enchanted permanent becomes tapped, destroy it."), and not for the fourth activation of
  Initiates of the Ebon Hand or Farrelite Priest in a turn ("... sacrifice this creature at the beginning of the next end step.").
- **A mana ability's own permanent pays only for its first activation of a payment** (S; older; `Taken` in `mana_abilities/filters.rs`): a spell for {W}{W}
  isn't offered with Blood Celebrant ("{B}, Pay 1 life: Add one mana of any color."), a Swamp and Phyrexian Tower, though the Swamp pays for a first
  {W}, and the Celebrant itself, sacrificed to the Tower, for the second ({W} alone with just the Tower is found).

## Left by replace-ref-614-16 (Dec 31)

- **The reference's example of tokens no effect creates** (XS, the text only; `crates/mtg-replace-ref`, for a clean-room agent). Its reading 5, the comment on its
  `create_tokens` pattern and `put_by_an_effect::tokens_created_as_a_cost` take Varchild's War-Riders' cumulative upkeep. A cost a resolving ability asks for is
  part of its effect (register `a-cost-a-resolving-ability-asks-for-is-part-of-its-effect`), so the example should be B.O.B. (Bevy of Beebles)'s loyalty cost.
  What the reference works out is right: it's told whether an effect creates the tokens. The comparison takes that from the engine, so that the sides agree
  is no evidence for the reading.
- **The reference can't be told of tokens created with counters** (XS; `crates/mtg-replace-ref`, for a clean-room agent). "Create a token that's a copy of
  target creature you control, except it enters with an additional +1/+1 counter on it" (Littjara Mirrorlake; also Ochre Jelly, incubate): its
  `create_tokens` has no counters, as its zone changes do. By its reading 29 the counters "the event itself gives" stay under a later copy effect, as
  the register's provisional `token-copys-counters-stay-under-a-later-copy-effect` has it. Until then the comparison skips such a creation when an
  effect applies to it (`compare::creates_tokens_with_counters`; 5 groups of the engine's tests).
- **A search for the mana value of a card whose characteristics are undefined finds cards with mana value 0** (S; older; `discard_rules.rs`,
  `search_rules.rs`): Disciple of Deceit's nonland card, put on top of the library with Library of Leng, has no known mana value (701.9c), so the search
  "can’t find any cards" (701.23c), as the NetRep has it for exactly these two (Nathan Long, Apr 28, 2014,
  https://apps.magicjudges.org/forum/topic/9735/: "you can search your library, but you won't be able to find anything"). The engine reads the number
  as 0 (107.2) and offers lands and other cards with mana value 0.

## Left by the review of deep-review-dec25-3 (Dec 31), older than the item; no card has the wording

- **"For each card returned this way" after a discard counts the cards discarded** (S; `this_way_sel` in `oracle/patterns/value_results.rs`). "Return all creature
  cards from your graveyard to your hand, then discard a card. You gain 1 life for each card returned this way." gains 1 life however many were returned:
  "returned this way" is read as what the last instruction that moved cards moved (`vars::IT`), whatever that instruction does. The pool's cards with another
  instruction between the two are read right.

## Left by the review of engine-fixes-dec25-1, points 1, 2, 4 and 6 (Dec 31), older than the item

- **Role tokens that one instruction creates for several creatures enter one after another** (XS): "for each of them, create a Monster Role token
  attached to it" (Become Brutes) should create them at the same time (CR 608.2f), as every other "for each" instruction's tokens are now. What a token is
  attached to as it enters is one field for the whole creation (`Game::token_attach`), so `simultaneous.rs` doesn't plan `Effect::CreateTokenAttached`.
  They're looked at together for triggers all the same, and no Role changes how another enters (CR 614.12), so no card in the pool is known to show it.
- **Tokens created one after another, a number of times, have no bound** (S): `tokens-made-at-once-capped` is about one creation. "Investigate that many
  times" (Piper Wright, Publick Reporter; Lonis, Genetics Expert), "populate X times" (Full Flowering) and "incubate 3 X times" (Progenitor Exarch) are a
  creation each time, so with a number in the millions the engine goes on until time or memory is up. Found by reading, not played.
- **A token that isn't a creature is asked what it attacks** (XS, the question only): the Food that Peregrin Took adds to tapped and attacking tokens is
  asked about as they are, though it never attacks (CR 506.3a), and so is any other permanent that isn't a creature put onto the battlefield attacking.

## Register entries that rest on tumblr.com or tappedout.net (engine-fixes-dec25-1)

These sites shut out Anthropic's crawler, so nothing new is read there. Every other citation of them was dropped from the register; these two stay until another source is found
(both readings were decided by the user and stand on their own reasons too).

- **`cyclopean-tomb-land-choice`** (tumblr.com, two posts of Sept 11, 2014): the only answer found on a land whose mire counters are already gone, that removing none doesn't follow the
  instruction. Without it: 608.2d and the "you must remove a mire counter" of the ruling of 2008-08-01, which is outdated for the number of counters. Searched Dec 30: the judge forum,
  Cranial Insertion, the judge blogs, magic.wizards.com, the Usenet rules group and the open web; Board Games Stack Exchange's API refused the search (too many requests from the address).
- **`other-than-damaged-and-equipped-creature`** (tappedout.net, a player's answer of July 14, 2015): the only answer found on Kusari-Gama's first half, that the damaged blocker isn't dealt the
  damage again. Without it: the rulings of Sigil of Valor and Public Execution, on "other" in the same position. Nothing was ever found on the second half. Searched Dec 23 and Dec 30:
  the same places, and Board Games Stack Exchange's API (one question on the card, on another point).

These lost the only outside answer to their very question, or the strongest one, and stand on what's named here (the review, Dec 30, looked again for others):

- **`encoding-ends-as-the-creature-phases-out`** (decided by the sources): Eli Shiffrin's answer in Cranial Insertion, 2013, with 702.26b and 702.26f. The dropped answer said that the rules manager had
  confirmed it. Near it since wizards-answers-1 (Dec 31): Jess Dunks of Wizards (Apr 28, 2026) on a prepared creature's copy in exile, whose duration ends the same way.
- **`conditional-attack-requirements-in-force`** (decided by the sources), for War's Toll with a limit of two attackers: Isaac King's way to count the requirements; no other answer has the pair.
- **`more-loyalty-activations-add-up`** (decided by a worker): the rulings of The Chain Veil and Oath of Teferi, and two answers by Nathan Long that tell the two kinds of effect apart. None has the
  two cards together.
- **`damage-life-loss-per-source`** (decided by the user): 120.4d's second example and Ob Nixilis's ruling. The rules manager's own words, that combat damage is a single event (2015), were found only
  on the dropped page.
- **`land-play-replaced-into-another-zone`** (decided by the user): Wizards' note on Horn of Greed (2026) and David DeLaney (1999) make the special action the test. A land that ends up in another
  zone is only in RulesGuru question 147, and perhaps in a forum answer on Lotus Vale seen through a search; and, since wizards-answers-1 (Dec 31), in Matt Tabak's post (Nov 26, 2024) on Dryad
  Arbor exiled by Containment Priest, which was asked about the turn's land play, not about triggers.
- **`could-block-judged-as-the-exchange-happens`** (decided by the user), for menace: Sorrow's Path's ruling, which counts evasion abilities, as menace is (702.111a).
- **`random-reselection-same-target`** (decided by the user): 603.2e, which a rules NetRep applied to becoming a target (2018). Wizards' Scourge FAQ (2003) leaves the question open.
- **`per-player-required-targets`** (decided by the user), for spells: 601.2c and Mass Mutiny's errata and ruling. An aside in Cranial Insertion (2025) speaks the other way.
- **`phyrexian-symbol-colored-reduction`** and **`phyrexian-symbol-announced-as-life-isnt-reduced`** (decided by the user): 107.4f, 118.7c and 601.2b, Ragemonger's ruling on hybrid symbols, and an
  article by a retired judge (2025).

`crates/mtg-replace-ref/README.md` (its reading on damage that can't be prevented) still quotes a tumblr.com post beside the rules and rulings that carry the reading. That citation is left for the
next clean-room agent there: only one may edit the crate, and another session (replace-ref-614-16) was changing it on Dec 30.

## Left by the review of deep-review-dec30, part 2 (Dec 31), older than the item

- **An earlier copy's choice still counts for three things** (S; 607.5a). When a permanent becomes a copy of something once more, or has another card's text,
  nothing was chosen for its new abilities; static, triggered and activated abilities go by that (`linked_statics.rs`, `Game::source_choices`). These read
  whatever was chosen last for the object by any of its abilities: what mana "of the chosen type" or "of the chosen color" may be spent on (`bind_restriction`
  and `bind_chosen` in `mana_abilities.rs`: Cavern of Souls), "Spend only mana of the chosen color to activate this ability" (`chosen_color_spend` in
  `payment_rules.rs`), and a number chosen at random or paid as life as it entered (the fallback in `Game::chosen_number`; `kw/choice_grammar.rs` and
  `kw/pay_any_amount_of_life.rs` don't keep it under their ability's link). A permanent that became a copy only once is right.
- **Three false alarms of the layers comparison over the recorded tests** (XS; the harness, since rulings-notes-4 of Jan 1): `layers_export.rs` writes out what "each color",
  "all colors" and "every basic land type" mean as words, and the reference then lets Sleight of Mind or Magical Hack change them; the engine rightly doesn't (612.2, `text_change::ability_says`).
  `mtg-tools layers-diff --snapshots` names `r612_002_words_the_text_says::what_a_card_only_means_isnt_changed` (Iridescent Angel, Dryad of the Ilysian Grove, Fallaji Wayfarer), and the
  comparison on Saturdays fails until the exporter leaves such a state out.

## Left by turing-machine-1 (Dec 31): the cost of undoing a casting

- **Each casting copies the whole game in order to be undone** (M, speed only; `cast_with_option` in `casting.rs`, CR 734.1). The copy has every object that ever existed (`Game::objects` never shrinks, as each zone
  change makes a new one) and the whole log, so it grows with the length of the game. In the forced game of `docs/turing-machine/README.md` (release build) one takes 3.7 ms after 50 steps of the machine (2,200 objects) and
  26.5 ms after 300 (9,400 objects); with 3.5 castings a step that's 93 of a step's 490 ms by then (13 of 60 stacks sampled there were in it), and over half of what a step has slowed down (340 ms at the start). An ordinary
  game has far fewer objects: its decks' cards and one more for each zone change. Objects behind an `Arc`, copied as they change, would make every copy of the game cheap, those of the castability checks (`CardGone`, `spell_characteristics`) too.

## Left by the review of verified-gap-6, half 1a (Dec 31), older than the item

- **Three rooms of Baldur's Gate Wilderness don't compile, and its map isn't known** (S; no player can own this promo dungeon in the engine: `STANDARD_DUNGEONS`
  in `dungeons.rs` lists the three of Adventures in the Forgotten Realms). Its room abilities would never trigger (309.4c): Reithwin Tollhouse ("Roll 2d4 and
  create that many Treasure tokens."), Circus of the Last Days ("Create a token that's a copy of one of your commanders, except it's not legendary.") and
  Ansur's Sanctum ("Reveal the top four cards of your library and put them into your hand. Each opponent loses life equal to those cards' total mana value.").
  And its text in the Scryfall data has no "(Leads to: ...)", so each of its 19 rooms counts as a bottommost one (309.5b, 309.6): the arrows have to be
  written down from the printed card. The rooms of the other four dungeons all compile: Mad Wizard's Lair, Oubliette and Throne of the Dead Three, which
  didn't, were added by this review (`tests/cr/r309_004c_rooms_that_move_cards.rs`).
- **Mana spent on a spell counts for "expend" only once the whole cost is paid** (S; read in the code, not played out or researched). 700.14 looks at the moment a cost is
  paid, and 601.2h lets the costs be paid in any order. So Trailtracker Scout sacrificed for the same spell, after the mana, should see its controller expend; the
  engine, which counts the mana at the end of the payment, doesn't trigger it.

## Left out on purpose by wizards-answers-1 (Jan 1, 2027)

These came up beside answers of Wizards' rules people (`docs/wizards-answers/index.tsv`; T = Tabak's post, `https://bsky.app/profile/wotcmatt.bsky.social/post/<id>`). Nothing found settles them, or they wait for other work.

- **The copy of a miracle trigger whose original was countered** (S; 702.94b; `kw/miracle.rs`; register `copied-miracle-trigger-casts-from-the-owners-hand`): the card stops being revealed as the original leaves the stack, and is still the same
  object in the same hand. The engine lets the copy's controller cast it. T 3meu2qoq45c2i was asked just this and gives no outcome.
- **Read ahead given to a Saga without chapter abilities** (S; 702.155b; `saga.rs`, `entering_lore`): Barbara Wright with Urza's Saga under Blood Moon, Alpine Moon or Blood Sun. The keyword comes from another effect, so by the letter the Saga
  would choose a number between one and its final chapter number, which is 0. The engine gives it no counter and asks nothing.
- **Caged Sun and the mana of a land's triggered mana ability** (M; 605.1b; `kw/mana_ability_added.rs`): not heard, on purpose. With Ashaya, Soul of the Wild, Badgermole Cub and Vorinclex, Voice of Hunger are lands, and the Sun should add one
  more mana for each time theirs do; but a Sun that is a land itself (Toph, the First Metalbender) would then trigger itself without end, which needs the postponed work on loops. T 3lfvqwpli3k2b and 3m7245jiwk22e (rows `unsettled`) leave open
  what the Sun as a land does.
- **Library of Leng** and the discards that a resolving spell or ability asks for as a cost: the user's decision of Dec 24 stands against T 3mdlcxfxcbk27, and the user has been asked ("Left by engine-fixes-dec23-6" above).

## Left by rulesguru-7, second half (Jan 1)

- **The hidden-cards property leaves out the face-down components of a face-up merged permanent** (XS; older; `crates/mtg-api/src/hidden.rs`, `hidden_variant`).
  It exchanges the cards of face-down permanents, spells and exiled cards with cards of a library and looks whether anything a player is shown changes, but
  doesn't do so for a card that lies face down under one that mutated onto it, so it wouldn't notice if that card were shown.

## Found by deep-review-jan1-a (Jan 1), older than the item

- **A copy of Metamorphic Alteration makes no copies** (613.2a, 613.8a): Metamorphic Alteration's effect is a static ability's copy effect. `static_copy.rs` (`collect`) looks for such abilities before any copy effect is applied, so a permanent that
  has one only from a copy effect makes none. Tried: Copy Enchantment enters as a copy of Metamorphic Alteration, the chosen creature is Hill Giant, it enchants Serra Angel: the Angel stays Serra Angel and should be Hill Giant. The copy effect that gives the
  ability has to be applied first (613.8a: it changes the existence of the other), with the later timestamp of `copied-static-ability-timestamped-from-the-copy-effect`. The same goes for Paleontologist's Pick-Axe // Dinosaur Headdress. The layer
  export (`layers_export.rs`) has to follow.
- **Three places take a static ability's timestamp from its object or the copy effect only** (613.7a; `GameObject::statics_timestamp`): the power a creature crews, saddles or stations with (`kw/crew.rs`), who controls a player who is searching (`player_control.rs`) and whose
  Opposition Agent takes a card found (`cast_rules.rs`). An ability an effect granted, or one in a text box got in an exchange, is as new as that effect in the layers and for hand sizes, and as old as its object there. It shows only with two such effects at once, one of them moved by
  Exchange of Words, say. `ActiveStatics::customs` and `rules` would have to carry the timestamp that `collect_statics` works out for the others.

## Left by deep-review-jan1-a (reported, not in its landing)
- `crates/mtg-layers-ref`, found by reading, not by a run: an object has static abilities from a "full text" effect (612.6) and another granted to it later. When the
  object gets a new timestamp, the second sentence of 613.7a keeps their order, but the reference seems to put the granted one first. No real card known to show it. For a
  clean-room agent (rule numbers and the crate only).

## Left by seventeen-lands-1 (Jan 1)

- **What `lands17` leaves out** (XS each; the tool, not the engine): the spell of a prepared creature isn't played in the trigger check, a Siege's chosen word isn't tried both ways, a cost paid for a mana ability
  that costs mana (Terrarion) isn't told apart from the spell's (the cases are in `docs/17lands/index.tsv` with class `board`), and a game that is in the data from both players' sides counts twice (3,728 games).
- **Triggers of kinds `lands17` never plays** (S, the tool): a quarter of those listed, among them another creature that enters, combat damage to a player, becoming tapped, a door unlocked, turned face up, a crime. The review staged each card's once
  by a scratch program (report, section 8).
- **Turns with a combat, or with two things done, are never played whole** (M, the tool): the outcomes check takes quiet half-turns only. The review compared what single combats came to once, by a scratch program (report, section 8); counters, which aren't told,
  would have to be guessed for it to say more.
- **What the outcomes check takes for a difference that is none** (XS each, the tool; the cases have class `tool` or `board` in the index). All Auras and Equipment of a player hang on one stand-in: it counts as a creature with toughness 20, a
  nonbasic land with a name of its own and an artifact, what an Aura does to its creature happens to it, it isn't modified (so Lion Umbra falls off), and an Aura that enchants a player is put on the other one. A card played from exile, by warp, as
  the land of an adventure or from the top of the library is taken to have been in hand; a card that left a graveyard unseen is still believed there; a land found or drawn by what it was played after isn't put where it was (a card more in hand here,
  or no way at all where ours draws none). A delayed trigger and a Siege's "defeated", whose texts have no "when", are taken for abilities activated. Not guessed: control until end of turn, permanents there from the opening hand (the Leylines), which
  permanent made the mana (Bat Colony, Barracks of the Thousand) or was sacrificed for it in the turn (Spymaster's Vault), what was chosen as something entered, what happened "last turn", effects that last from the turn before, token copies of a
  legendary card, cards outside the game or in the other player's library (Bribery), what is random (Outlaws' Merriment) or drawn after a shuffle, a card named, what is cast in the end step, and a loyalty other than the printed one, 1 and 12 (one
  that was just what the ability costs). All but the first guess get 40 runs, too few for three choices at once, and a guess is about one thing (a speed, or the graveyards). The search ends when the first run has no way to do what was done, though an
  earlier choice could have made one (what Taskmaster, Mercenary Mimic becomes a copy of).

## Left by the review of rulings-notes-4 (Jan 1), older than the item, found by reading

- **"End this effect" ends every such effect of its permanent** (XS; 116.2c, 611.2; `kw/end_this_effect.rs`). A creature that has the abilities of two Licids (Experiment Kraj with +1/+1
  counters on both) and used both pays for one and ends both: the marked effects are found by their source, not by the ability whose action is taken. No printed card has two.
- **A text change doesn't reach what was found out as a spell was cast** (XS; 612.2; `text_change.rs`). Whether "you controlled a Faerie as you cast this spell" (Faerie Fencing; a Mount, Steer Clear) and
  "the number of Mountains you control as you cast this spell" (Jaws of Stone) are found out as the spell is cast and kept. Should the word be changed while the spell is on the stack, the new one
  would have to be asked about that moment.

## Left by xmage-tests-3, part 1 (Jan 1)

- **A spell with {X} is never offered with an ability that depends on the mana value its X gives it** (M; 601.2b, 202.3e; `granted_casting_keyword` in `casting.rs`). Henzie "Toolbox" Torre: "Each creature spell you cast with mana value 4 or
  greater has blitz." The player announces the alternative cost and then X in the same step, so Walking Ballista ({X}{X}) can be cast with blitz for X = 2 or more, and an X of 1 makes the casting illegal (as 601.3a-b let a player consider
  the choices to come for prohibitions and flash). We look at the card with X as 0, so blitz isn't offered at all. The fix would offer it if some X makes the spell qualify, and keep X from being less. Plays it: XMage's
  `HenzieToolboxTorreTest#test_XCost_DoubleX_LowManaValue_CantUseBlitz` (its other tests of X need the translator's `getPermanent`).

## Left by xmage-tests-3, part 2 (Jan 1)

- **Loops of mandatory actions that grow the game aren't recognized as a draw** (L; 104.4b, 733.4; deferred with the other loops: register `growing-loops-run-to-the-limit`, `endless-process-stops-at-a-limit`). Five of XMage's tests play one:
  `GameIsADrawTest#GameDrawByInfiniteLoop`, and four of `TriggeredManaAbilityLoopRuleTest` with triggered mana abilities (Caged Sun as a land, with Toph, with Ashaya and March of the Machines, two of them, and one while a spell is being paid for, 605.4a). There the engine stops at its
  limit, and the game goes on. A sixth is Grindstone with two Progenitus.
- The spell with {X} of part 1, above, also stops `HenzieToolboxTorreTest#test_XCost`, `#test_XCost_DoubleX` and `#test_XCost_WithOtherMana`.

## Left by wizards-answers-2 (Jan 2)

- **The power and toughness a copy effect's exception gives a copy of a noncreature** (XS, a reading without a register entry; older than the item; 208.3a, 707.9b; `drop_pt_of_noncreature_copy` in `layers.rs`). "Except it's 7/7" does
  nothing here if the copied permanent is no creature and has no power and toughness of its own, also once the copy becomes a creature. That follows the rulings of Quicksilver Gargantuan (Jan 1, 2011: "If it later becomes a creature ...
  again, it won't be 7/7") and Mindlink Mech (Feb 18, 2022: "a copy effect can't set the power and toughness of a permanent if being a creature isn't part of that permanent's copiable characteristics"). 208.3a, by which an effect that
  sets them "is created even though it doesn't do anything unless that permanent becomes a creature", could be read against them. Register the reading, or ask. A copied Vehicle has its own power and toughness, so the exception
  works there (Saw in Half, https://bsky.app/profile/wotcmatt.bsky.social/post/3llzpclzc4k2z).
- **Space Beleren with Advanced Tactics** (the post 3lseioymbj222 names both): Advanced Tactics isn't supported, so only Space Beleren with Raging River is played out.

## Left by rulesguru-8 (from its report, Jan 2, 2027)
- A token copy followed by "When you do" counts once (no legal card says it); `Ctx::only_started` isn't reset for each instruction in `simultaneous.rs` (no known card).
- Property 11 wasn't rerun over the whole pool after the change to copies of escaped spells, and its fixture has too few graveyard cards to cast most escape cards.
- The test r605_003 `a_payment_near_the_most_mana_there_is_is_found_fast` has a 60-second limit; it took 64.6 s once with two builds running, 36 s alone.

## Left by deep-review-dec30, part 1, and its review (Dec 31)

- **The clean-room replacement reference applies a replacement effect again to what a redirection brings after it** (S; `crates/mtg-replace-ref`, for a
  clean-room agent: the brief is in `docs/agents/items/replace-ref-614-16.md`). By 614.5 it has had its one opportunity (register
  `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`). Until then `mtg-replace-compare` counts such boards at that reading, and only where
  the engine's log says that an effect which could be applied was left out (`Record::too_late`, `compare::used_before_more_came`).
- **An effect on what two redirections bring to the same recipient isn't offered between them** (S; older than the item, found by its review with
  `mtg-replace-compare damage --all-choices`). A player is dealt 4 damage and their Warrior en-Kor 2, with Pariah on their Phytohydra and Warrior en-Kor's
  ability activated once for the Phytohydra. Both redirections are applied before the Hydra's effect: 5 counters. By 616.1 the player may also have it
  replace what one of them brings before applying the other: 4 counters and 1 damage, or 1 counter and 4 damage (614.5). They're asked only if the Hydra
  is dealt damage itself too. Nor is a redirection offered that would bring more only after another one: a player with Empyrial Archangel and a Palisade
  Giant that Treacherous Link is on is dealt 2 damage, and the Giant 2. If they have the Archangel's effect come first, the Link's is applied to the
  Giant's 2 without asking whether the Giant's effect, on what the Archangel is dealt now, comes first (then all 4 would be dealt to the player). Four
  boards of 120,000 with many of these cards. To do: `damage_together::offer` offers the effect once a second redirection to the same recipient is
  reached, and `Round::arriving` looks at damage that was already moved in the round too.

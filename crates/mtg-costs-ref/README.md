# mtg-costs-ref: a clean-room reference for costs

A small, self-contained model of determining and paying the total cost of spells and
activated abilities, written only from the Comprehensive Rules (`data/comprehensive-rules.txt`,
effective 2026-11-06, and its examples), the card rulings (`data/rulings.jsonl.gz`) and Oracle
text (`data/oracle_cards.jsonl.gz`), without reading the engine, so the two can be compared
(work item nversion-costs-2). It has no dependency on `mtg-engine`; its tests use `mtg-data`
only for the `cr!`, `cr_example!` and `ruling!` citation macros and to check that each card it
models still has the Oracle wording it was built from. Like the other `*-ref` crates, its
citations don't count towards `mtg-tools cr-coverage` (which skips crates whose name ends in
`-ref`) or `rulings-coverage` (which reads only the engine's and the API's tests).

**CR update, 2026-12-23.** The crate was written from the CR effective 2026-09-25 and then
compared, rule by rule, with the one effective 2026-11-06. No rule it models changed in
substance, so its behavior didn't change: 601.2 and 602.2 only name another rule for illegal
actions (734, formerly 733), and 202.3b and 202.3c only gained references to 712 and 713 (meld
cards, now 713, are no longer double-faced cards; a melded permanent's mana value is
computed as before). One new rule has a kind of cost the model lacks: beam me up (702.196),
listed under "What it leaves out".

## Entry points

| Function | Rules | What |
|---|---|---|
| `cost::spell_total_cost(&SpellCast, &Announcement, &mut Policy)` | 601.2b, 601.2f, 118.7–118.9, 107.3a–b, 202.3e | the locked-in total cost of a spell from the announced choices, and its mana value on the stack |
| `cost::all_spell_total_costs` | 601.2f, 118.7e | every total cost reachable over the player's choices (order of reductions, hybrid halves) |
| `cost::offered_alternatives`, `cost::offered_additional` | 118.8, 118.9 | the alternative and additional costs on offer (the card's own, then those granted by effects); an `Announcement` names them by index |
| `pay::can_pay`, `pay::payment_shapes`, `pay::pay` | 601.2g–h, 118.3, 605.3a, 702.51, 702.66, 702.126 | whether the total cost can be paid, every legal payment shape, and a payment that follows a `Policy` |
| `cast::cast` | 601.2a–h | the whole cast: move the card to the stack, determine, pay |
| `activate::can_begin_activation`, `ability_total_cost`, `all_ability_total_costs`, `activate` | 602.2, 602.5, 606 | the activation equivalents |
| `mana::mana_value`, `ManaCost::mana_value`, `ManaCost::colors` | 202.2, 202.3 | mana value of every kind of object 202.3 names, colors |

**Decision points.** Every choice the rules leave to the player while determining or paying is a
`Decision` (`DecisionKind` + the options, in a fixed order); its options are exactly the legal
choices from which a complete payment remains possible (the reference searches ahead). A
`Policy` answers: `First` (the first listed option), `Scripted(choices)` (each asked decision
takes the next scripted choice, which must be one of its options, else `IllegalChoice`; once
the script is used up, the first option) or `Callback`. Decisions with one option are recorded
in the trace as forced and never asked (so they don't consume script entries). The decisions:

1. `ReductionOrder` (601.2f) and `ReductionHalf` (118.7e) while determining the total cost;
2. if the total cost includes a mana payment (reading 29), `ManaAbility` per mana ability of
   the payer's permanents, in battlefield order (601.2g): skip it or activate it for one of
   its outputs; an ability whose cost neither taps nor sacrifices its source is offered again
   after each activation until it is skipped (reading 8);
3. `ChooseObject` for "tap an untapped ... you control" costs, then `Convoke` and `Improvise`
   per creature / artifact;
4. `ChooseObject` for sacrifices, discards, exiling from the hand, then exiling from the
   graveyard as a cost (counters, loyalty and life are paid without a choice);
5. `Delve` per graveyard card, then `SpendMana` per symbol, in the order {W}{U}{B}{R}{G}, {C},
   {S}, restricted generic, generic (mana of equal attributes is interchangeable, so a shape
   records which mana paid which bucket, not which land made it).

Whether a payment can still be completed (`can_pay`, and the options of every decision) is
decided on counts, not one object or one mana at a time (`src/pay/assign.rs`): every object
that can still help is described by the ways it can be used (the mana its abilities make,
convoke, a cost that taps, sacrifices, discards or exiles it, delve, also after it got to the
graveyard by paying another cost), equal objects are one group, and equal mana is one number.
Objects without a real choice are settled at once, and matching all their units to the
required buckets is a small maximum-flow problem. Only groups with a choice that matters (two
mana of one color or two of another, life paid for mana, a card that is in the graveyard only
if it was discarded) are searched, by how many of their objects are used in each way, with
Hall's condition on a relaxation to drop what can't work; of a group larger than the mana
that isn't generic, all the other objects make what gives the most generic mana. So the size
of X hardly matters: X = 3,000 paid by 3,000 lands is answered, and paid, in milliseconds.
Repeated activations of one mana ability take its outputs in the order listed, so each
multiset of outputs is one payment. Enumerating every shape of a board with very many shapes
can still run out of the search budget (`PayError::Budget`).

`PaymentShape` lists what was used (mana abilities and their output, permanents tapped,
untapped, convoked, improvised, sacrificed, cards discarded, exiled, delved, counters, life,
mana spent per bucket and the mana left in the pool). `payment_shapes` with `minimal: true`
(the default) leaves out shapes that activate a mana ability whose whole output stays unspent;
with `minimal: false` those are listed too (they are legal: 118.3a, 106.4a), with a repeatable
mana ability activated at most once per mana in the total cost.

## What the model covers

- **Mana symbols** (107.4): generic `{N}`, `{W}{U}{B}{R}{G}`, `{C}`, `{X}`, hybrid `{W/U}`,
  monocolored hybrid `{2/W}`, colorless hybrid `{C/W}`, Phyrexian `{W/P}`, hybrid Phyrexian
  `{W/U/P}`, snow `{S}`; parsing and printing; colors of a mana cost (202.2); mana value
  (202.3, 202.3a–g, including back faces, melded permanents, split cards).
- **Announcements** (601.2b): the alternative cost (one at most, 118.9a), the times each
  additional cost is paid (kicker once, multikicker any number, buyback, mandatory always),
  the amount for "pay any amount of mana", X, the nonhybrid equivalent of each hybrid symbol
  and the payment of each Phyrexian symbol (118.13a), the emerge sacrifice (702.119c), the
  targets (601.2c, for costs that depend on them). Validated: a kicker paid twice, an X for a
  spell with no X, an X other than 0 when paying neither the mana cost nor an alternative cost
  with X (107.3b), a hybrid half not on the symbol, a wrong count of choices.
- **Bases**: the mana cost, an alternative cost (a stated cost, "without paying its mana
  cost", a cost "equal to its mana cost", emerge), the activation cost (602.2b); no mana cost
  is unpayable (118.6), and stays so under increases (118.6a), while an alternative cost can be
  paid.
- **Costs**: mana, life (fixed or X), sacrifice (filtered, a specific permanent, this
  permanent), discard, exile from hand, exile from graveyard, tap untapped permanents, `{T}`,
  `{Q}`, remove or put counters on this permanent, loyalty `[+N]`, `[−N]`, `[−X]`.
- **Cost-changing effects** as data, from permanents (with "as long as this is untapped"), from
  the game, or the spell's / ability's own text: increases by any cost (mana including colored,
  life, non-mana, loyalty) per a count; generic reductions per a count, capped ("can't reduce
  by more than {5}") or with the one-mana floor of activated-ability reducers; reductions by
  mana symbols (colored, colorless, hybrid, Phyrexian, snow, 118.7b–g), optionally
  "reduces only the amount of colored mana you pay"; "costs three mana" minimums (Trinisphere);
  granted alternative costs (Jodah, Fist of Suns, Omniscience) and additional costs (Chorus of
  the Conclave); granted payment keywords (Inspiring Statuary); "mana of any type can be spent"
  (118.14). Scopes: spells by characteristics and caster (you / opponents / anyone), "except
  during its controller's turn", cast from a zone, paid with a named alternative cost
  (Catalyst Stone), with a target matching a filter, which can name the very object ("that
  target this creature": Terror of the Peaks, Spellwild Ouphe; Kopala's "a Merfolk you
  control"); strive and Fireball count targets through `TargetsBeyondFirst`; abilities by
  source, activator, loyalty only, keyword, target. Counts: one, fixed, targets beyond the first, permanents matching a filter,
  total power (never below 0), counters on the source, opponents still in the game.
- **Determination order** (601.2f): base + additional costs + increases, then reductions (in
  an order the player chooses when it can matter), then effects that directly affect the total
  cost, then locked in (the counts and effects are read before any mana ability or payment).
- **Payment resources**: the mana pool (each mana with its type, its source's types, subtypes
  and snow, and an optional "spend this mana only" restriction for spells and/or abilities by
  filter, 106.6), permanents with mana abilities as data (`{T}`, sacrifice this, pay life;
  one of several outputs; summoning sickness for creatures; abilities that neither tap nor
  sacrifice their source activated as often as wanted), convoke (702.51), improvise
  (702.126), delve (702.66), affinity (702.41) and undaunted (702.125) as reductions, emerge
  (702.119), life (118.3b, 119.4), counters, "spend only mana produced by [sources]" (Myr
  Superion), "spend only [colors] mana on X" (Consume Spirit, Crimson Hellkite).
- **Activation** (602, 606): only the controller (602.2), `{T}`/`{Q}` of a summoning-sick
  creature (602.5a, 302.6), "activate only once each turn" counted on the object across a
  change of control (602.5b) and per acquisition for acquired abilities (602.5c, reading 23),
  sorcery timing (602.5d), loyalty abilities once per turn at sorcery speed with a
  per-permanent allowance for effects like Oath of Teferi (606.3), loyalty costs combined (606.5) and checked (606.6),
  mana abilities refused (they are activated while paying).
- **Overflow**: every amount is a `u64` with checked arithmetic; a component of the total
  cost, or the total, that doesn't fit is `CostError::Overflow` (it couldn't be paid anyway),
  reductions and counts saturate, mana value saturates at `u64::MAX`, and payments work on
  counts, so a huge X is unpayable at once (a search that still grows past its budget of
  states, or a payment of more than 250,000 decisions, is `PayError::Budget`).

## Tests

`tests/costs/` (one test binary, 133 tests):

- CR examples (`cr_example!`): 601.2h (Altar's Reap and Thunderscape Familiar), 107.4e
  ({G/W}{G/W}), 107.4f ({W/P}{W/P}), 202.2a, 202.3 ({3}{U}{U}), 202.3b (Huntmaster of the
  Fells, the Clone, Insectile Aberration), 202.3f (both), 202.3g, 602.1a, 606.5 (Carth the
  Lion), 702.51b (Heartless Summoning and Siege Wurm).
- Cards and their rulings (`ruling!`): Chorus of the Conclave, Thalia Guardian of Thraben,
  Trinisphere, Defense Grid (with Sapphire Medallion; Two-Headed Giant), Sphere of
  Resistance, Goblin Electromancer, Helm of Awakening, Animar, Ugin's Conjurant with Ugin the
  Ineffable, Fireball, Blasphemous Act, Ghalta, Treasure Cruise, Thoughtcast, Stoke the Flames,
  Reckless Charge, Force of Will, Snapcaster Mage, Kavu Titan (with Heartless Summoning),
  Archangel of Wrath, Everflowing Chalice, Comet Storm, Capsize, Gitaxian Probe, Kitchen Finks,
  Spectral Procession, Lodestone Golem, Jodah, Omniscience, Fist of Suns, Altar's Reap,
  Thunderscape Familiar, Tormenting Voice, Toxic Deluge, Shrapnel Blast, Elder Deep-Fiend,
  Whir of Invention, Inspiring Statuary, Lethal Scheme, Wild Cantor, Khalni Hydra, Demilich,
  Edgewalker, Morophon (with Aang, Master of Elements), Valiant Changeling, Grand Arbiter
  Augustin IV, Derelor, Blinding Flare, Gloom, Kopala, Terror of the Peaks, Catalyst Stone,
  Ancestral Vision, Void Winnower, Eldrazi Temple, Myr Superion, Consume Spirit, Icehide Troll,
  Training Grounds, Heartstone, Suppression Field, Crimson Hellkite, Pteramander, Ghostfire
  Blade, Carth the Lion, Eidolon of Obstruction, Oath of Teferi, The Chain Veil, Treasonous
  Ogre, Volrath the Shapestealer, Likeness Looter and Lazav the Multifarious (a once-each-turn
  ability copied again), Siege Wurm, Selesnya Evangel, Llanowar Behemoth, Spellwild Ouphe,
  Jubilant Skybonder, Ashling, Rimebound, Underworld Breach and Teval with Tormenting Voice (the card discarded,
  Fiery Temper or Darksteel Colossus among them, does or doesn't reach the graveyard),
  Riverwheel Sweep with Stormcatch Mentor (each hybrid symbol's half is
  announced before a reduction of {1} or {2} applies: 601.2b, 601.2f, 118.7).
- Payment shapes and policies, reductions by every kind of symbol, the readings below where
  they are observable, overflow (X, multikicker, reductions, total power, loyalty −X, life
  at the `u64`/`i64` limits), searches on large boards (forty lands, a forty-card
  graveyard), and costs without a mana payment (reading 29).

`src/pay/tests.rs` (unit tests):

- `src/pay/brute.rs`, compiled only for the tests, is the exhaustive search the crate used at
  first: one object or mana at a time, on copies of the game. On random small boards and costs
  (seeded; every kind of cost, mana ability and payment keyword) every entry point must give
  the same result as it: `can_pay`, all the payment shapes, and `pay` with its trace, shape and
  final game, following the first options or random ones. For more cases after a change of the
  search:
  `MTG_COSTS_REF_SEEDS=10000..110000 cargo test --release -p mtg-costs-ref --lib these_seeds -- --ignored`.
- X = 3,000 paid from the pool, with lands, with lands that offer choices, with life, with
  convoke, improvise and delve, and beside a sacrifice.

## What it leaves out

- Legality of casting and activating beyond costs: permission to cast from a zone (601.3; the
  model only checks an alternative cost's own zone, e.g. flashback from the graveyard, so an
  alternative cost an effect grants, such as Jodah's, is offered from any zone), timing of
  spells, targets' legality (601.2c, its example), divisions (601.2d), modes (700.2, 601.4's
  example), splice (702.47), 601.3a–e and their examples (Void Winnower and Rolling Thunder,
  bestow, Garruk's Horde, Melek). The announced targets only feed costs. 601.4's look-ahead
  isn't modeled either: see reading 28.
- Costs paid while resolving (118.12 and its examples: Standstill, Gather Specimens),
  118.11's example (Psychic Vortex: a replacement modifying the payment), special actions'
  costs (107.3d, 118.13c: suspend, morph), cumulative upkeep, "if able" (118.8c).
- Replacement effects on payments (e.g. Vorinclex on loyalty counters, Carth's ruling about it),
  triggered mana abilities (605.4a), mana abilities with a mana cost (filter lands, Signets),
  cost changes to mana abilities (Gloom on a white enchantment's mana ability), mana
  abilities whose cost sacrifices another permanent (Ashnod's Altar) or that are limited to
  once each turn (Kozilek's Translator), mana produced by spells, "mana of the type a land
  could produce", Doubling Cube-style pool changes. A spend restriction is one filter (all
  of its conditions), and filters can't ask whether a mana cost has {X}, so Troyan's and
  Helga's "... or spells with {X} in their mana costs" isn't expressible.
- Cost increases containing hybrid, Phyrexian or X symbols, or X life (refused with
  `CostError::UnsupportedIncrease`), X defined by text (107.3c, 107.3e–f), Y (107.3p).
- Copies of spells, split/fused spells' total costs (only their mana values), face-down
  spells, double-faced spells' costs (only mana values), Adventures, prototype, bestow,
  overload, evoke, dash and the other alternative-cost keywords (they are expressible as
  `AltBase::Cost`, but untested), except web-slinging (702.188), sneak (702.190) and beam me
  up (702.196, new in the CR of 2026-11-06: Open Communications), which aren't expressible:
  their costs include returning a creature you control to its owner's hand, and
  `NonManaCost` has no such cost; cycling and other abilities of cards not on the battlefield
  (Fluctuator; Eldrazi Temple's ruling on such abilities), sticker kicker (702.33h), Security
  Rhox's "spend only mana produced by Treasures to cast it this way" (an
  alternative-cost-level restriction), teams beyond the active-team check, Drain Power.
- Where a card discarded or a permanent sacrificed as a cost goes when a replacement effect
  moves it somewhere other than a graveyard (614.6: Rest in Peace, madness, Darksteel
  Colossus). The model doesn't know such effects; the caller says that they apply:
  - a card: `Card::discard_misses_graveyard` (default `false`). It is listed in
    `PaymentShape::discarded`, but then it is in no zone of the game returned, and nothing
    says where it went. 701.9c (a card discarded into a hidden zone without being revealed
    can't pay for a discard that asks for a characteristic) isn't checked.
  - a permanent: there is no flag. A sacrificed nontoken permanent goes to the graveyard of
    its `owner`, a token nowhere. `Permanent::owner` is used for nothing else (filters and
    costs look at `controller`), so a caller expresses a permanent that would be exiled
    instead by an `owner` who isn't in the game: it is listed in `PaymentShape::sacrificed`
    and then leaves the model. (`token: true` would do the same, but filters that ask for a
    nontoken permanent see it.)
- New object identities on zone changes (CR 400.7): a sacrificed nontoken permanent's card
  keeps the permanent's id in the graveyard, for traceability, with its types, subtypes,
  colors, snow and power, and its mana value as a generic mana cost.

## Readings

Each place where the rules, rulings and Oracle text left the reference a choice, numbered for
the comparison item (nversion-costs-2):

1. **Order of reductions.** 601.2f lets the player apply reductions in any order. Generic
   reductions and reductions by mana symbols that spill their excess into generic mana
   (118.7b–d, g) each take a fixed amount from one component, so they commute. The order is a
   decision (`ReductionOrder`) only while it can matter: when one of the remaining reductions
   has a one-mana floor ("can't reduce the mana in that cost to less than one mana"), or when a
   reduction that "reduces only the amount of colored mana you pay" (Morophon, Edgewalker, the
   Defilers) remains with one that spills into generic mana (Aang, Master of Elements; Khalni
   Hydra) and they share a type of mana: Morophon then Aang turns {5}{W}{W}{U} into {1}, Aang
   then Morophon into {2}. Otherwise they are applied in the order collected (permanents in
   battlefield order, then other effects, then the spell's or ability's own, then emerge's);
   a reduction of nothing (a count of 0) is left out.
2. **The one-mana floor** counts all mana in the cost, colored and snow included, and never
   adds mana (Training Grounds' rulings of 2025-10-02: {2}{G} costs {G}, {2} costs {1}, {R}{R}
   is unaffected; Suppression Field's {2}{R} back to {R}; Zirda's and Biomancer's Familiar's
   rulings agree): {2}{S} costs {S}.
3. **Restricted generic first.** Generic from X with "Spend only [colors] mana on X" is still
   generic (Helm of Awakening's ruling; Training Grounds' ruling on Crimson Hellkite).
   Generic reductions, and convoke, improvise and delve, take it before the unrestricted
   generic: the choice isn't visible in the game and is never worse for the payer.
4. **Convoke, improvise and delve aren't mana.** The X-color restriction and "spend only mana
   produced by [sources]" limit mana spent, not creatures tapped, artifacts tapped or cards
   exiled; those may pay restricted generic (Hogaak, Arisen Necropolis's "You can't spend mana
   to cast this spell. Convoke, delve" relies on the same reading).
5. **Snow.** `{S}` is paid only by mana from a snow source (107.4h); floating mana from an
   undescribed source isn't snow. Convoke, improvise and delve can't pay it: they replace
   "generic mana in this spell's total cost", and although Icehide Troll's ruling calls {S}
   "a generic mana symbol", it adds that {S} is "a cost that can be paid by one mana that was
   produced by a snow source", and 107.4h keeps generic reductions off it, so the reference
   keeps {S} apart (no rule or ruling says whether convoke can pay {S}). "Mana of any type"
   can't pay it either (Icehide Troll's ruling), but it does satisfy colored, colorless and
   "Spend only [colors] mana on X" requirements (118.14: spent "as though it were colorless
   mana or mana of any color"; 609.4b).
6. **Payment order** (601.2h, "in any order"): taps first, so a permanent can be tapped for
   `{T}`-like costs, convoke or improvise and then sacrificed (Inspiring Statuary's ruling);
   then sacrifices, discards and exiles from the hand; then exiles from the graveyard as a
   cost; then delve and mana. So a card discarded, or a nontoken permanent sacrificed, for the
   same spell can then be exiled by delve or a graveyard-exile cost (601.2h orders nothing
   among these costs; Underworld Breach's ruling says so for escape, no ruling for delve). A
   discarded card that a replacement effect puts elsewhere (`Card::discard_misses_graveyard`)
   can't: it pays only the discard. Tokens don't reach the graveyard in the model (a
   token isn't a card, so delve could never exile it).
7. **The emerge creature** (and any permanent to be sacrificed) may be tapped for mana in
   601.2g (Elder Deep-Fiend's ruling), or tapped for convoke, before it is sacrificed.
8. **Mana abilities** are activated in battlefield order (the order changes nothing). One
   whose cost taps or sacrifices its source is activated at most once; one whose cost is only
   life (Treasonous Ogre's "Pay 3 life: Add {R}") can be activated again and again (605.3c
   only forbids it during its own activation) while the life can be paid, and, to bound the
   search, at most once per mana in the total cost. Mana floating before the payment is used
   as is.
9. **Trinisphere** compares the mana in the total cost only (life and other costs don't count:
   its ruling's "the mana component of the spell's cost"), adds generic mana, and applies to
   alternative costs with little or no mana: Force of Will's alternative cost costs {3} plus 1
   life plus the exiled card; "without paying its mana cost" costs {3}. It doesn't make an
   unpayable cost payable (118.6a).
10. **X under an alternative cost.** With an alternative cost that has no X, or "without paying
    its mana cost", X must be announced as 0 when the mana cost has {X} (107.3b; Jodah's, Fist
    of Suns' and Omniscience's rulings); X still applies to X in additional costs when the mana
    cost has none (Toxic Deluge's ruling). An X announced for a spell or ability with no X
    anywhere in its costs is refused.
11. **"Pay any amount of mana"** (Chorus of the Conclave) is announced as an amount N with the
    other 601.2b choices, whatever mana is available, and adds {N} generic to the total cost;
    reductions can reduce it and convoke can pay it (Chorus's ruling), and the creature's
    counters are the announced N, not what was paid (as for X: Ugin's Conjurant's and Lodestone
    Golem's rulings).
12. **Hybrid reductions** (118.7e): the half is chosen once per printed symbol of the reducing
    effect, and applies to all of its "for each" multiples (no Oracle card reduces a cost by a
    hybrid, Phyrexian or snow symbol, so 118.7e–g are modeled from the CR alone).
13. **Phyrexian symbols in costs** are announced as mana or 2 life (601.2b); one announced as
    life is not mana of its color, so colored reductions don't reduce it (a {B} reduction on
    {1}{B/P} paid with life takes the {1}). A reduction by a hybrid Phyrexian symbol reduces
    one mana of either of its colors, chosen like a hybrid half (118.7f names "that symbol's
    color"; such a symbol has two).
14. **Colored increases** (Derelor's {B}) add a colored requirement; increases are added before
    any reduction (Lodestone Golem's, Sapphire Medallion's rulings), so a colored reduction can
    reduce a colored increase.
15. **Counts** of "for each" effects are read once, as the total cost is determined: after the
    card moved to the stack (601.2a), before any mana ability (Blasphemous Act's, Ghalta's,
    Khalni Hydra's rulings). A total power below 0 reduces nothing (Ghalta's ruling).
16. **A targeted increase or reduction** applies once however many of the spell's targets
    match it (Kopala's, Spellwild Ouphe's rulings); the "this creature" abilities of different
    objects are different effects, each applying when its own object is targeted (Spellwild
    Ouphe's, Jubilant Skybonder's rulings). "For each target beyond the first" counts
    announced targets, players included.
17. **Caps** ("can't reduce ... by more than {5}") apply to that effect's own reduction only.
18. **Emerge's reduction** is a generic reduction of the total cost, ordered with the others
    (reading 1); colored mana is never reduced by it (Elder Deep-Fiend's ruling); the
    sacrificed permanent's mana value is its mana value on the battlefield ({X} as 0).
19. **Two-Headed Giant**: "except during its controller's turn" is false for every player of
    the active team (805.4; Defense Grid's ruling). The model gives the active team as a list
    of players.
20. **Opponents** for undaunted are the players other than the caster who haven't left the
    game (702.125b); teams aren't modeled.
21. **Spend restrictions** (106.6) are checked against the spell's characteristics on the stack
    (X counted: Ashling, Rimebound's and Helga's rulings) or the ability's source's
    characteristics. Floating mana from an undescribed source satisfies no "produced by
    [sources]" requirement.
22. **Summoning sickness** (302.6, 602.5a) stops a creature's `{T}` mana abilities in 601.2g as
    well as its other `{T}`/`{Q}` abilities; it doesn't stop convoke (Stoke the Flames'
    ruling), mana abilities without `{T}`, or costs that tap it for another permanent's
    ability or a spell ("tap an untapped creature you control").
23. **"Activate only once each turn"** is counted per object and per ability identity, the
    opaque `ActivatedAbility::key` the caller supplies: which instance of the ability it is
    (113.2c), the object it came from (602.5c) and which acquisition of it. An ability acquired
    again is a new ability with its own allowance, even if it comes from the same object as
    before (Volrath, the Shapestealer's, Likeness Looter's and Lazav, the Multifarious's
    rulings), so it needs a new key; 602.5c alone names only the object it came from. While the
    object keeps the instance, its key and its count stay, also when its controller changes
    (602.5b). An ability the object has of itself isn't acquired, so it keeps one key
    throughout, also if a copy effect or a loss of abilities hides it for a while (the rules
    and rulings don't say so outright). A caller whose keys name only the ability and its origin
    gets one count for all acquisitions from that origin.
24. **Loyalty**: mana increases (Eidolon of Obstruction) add mana and leave the loyalty cost
    alone; loyalty increases (Carth) combine with the loyalty cost into one net number of
    counters (606.5), and 606.6 checks the combined number. Loyalty activations are counted
    on the permanent, whoever activated them (606.3); extra activations (Oath of Teferi, The
    Chain Veil) are an allowance the harness sets on each planeswalker the effect covers.
25. **Unpayable** (118.6): a total cost marked unpayable can't be paid, whatever the resources;
    a flashback "equal to its mana cost" of a card with no mana cost doesn't exist
    (`AlternativeUnavailable`, Snapcaster Mage's and Ancestral Vision's rulings).
26. **Policy defaults**: decisions with one legal option aren't asked; "first option" order is
    skip before activate, skip before convoke/improvise/delve, choices in battlefield / hand /
    graveyard order, mana classes in sorted order (W, U, B, R, G, C; then by source and
    restriction).
27. **Overflow**: an amount that doesn't fit in 64 bits (a component of the total cost as it
    is added up, or the whole total) is an error (`CostError::Overflow`), not a cost: Fireball
    with X = 2^64 − 1 is one. Counts and reductions saturate (total power is summed exactly),
    and mana value saturates.
28. **Offered costs**: the alternative and additional costs an effect grants are offered by the
    spell's characteristics before X and targets are announced (X = 0, no targets), not with
    601.4's look-ahead.
29. **Mana abilities only for a mana payment.** 601.2g gives the chance to activate mana
    abilities only "if the total cost includes a mana payment" (also 118.2, 605.3a; 602.2b for
    abilities), so for a total cost without one none is activated, not even to put a
    sacrificed permanent into the graveyard for another part of the cost. No rule says in so
    many words whether {0} is a mana payment; it is a judgment that it isn't: {0} "represents
    zero mana" and stands for "a cost that can be paid with no resources" (107.4d), paying it
    is only acknowledging it (118.5), and if it counted, a mana component reduced to {0}
    (118.7, 601.2f) would still include a mana payment (118.3a's "players can always pay 0
    mana" says that such a payment succeeds, not that a cost includes one). So a mana cost of
    {0}, one reduced to {0}, a spell cast "without paying its mana cost" with only non-mana
    additional costs, and an activation cost of only {T}, {Q}, loyalty or the like include
    none. How each Phyrexian symbol is paid is announced (601.2b, 118.13a) before the total
    cost is determined (601.2f), so symbols announced as 2 life are life, and a cost whose
    symbols were all announced so includes no mana payment, though 107.4f calls them mana
    symbols; one symbol announced as mana is enough for a mana payment. Convoke, improvise and
    delve apply only once the total cost is determined (702.51b, 702.126b, 702.66b) and replace
    paying mana, so a cost they pay entirely still includes a mana payment, and mana abilities
    may be activated.

## Differential harness (nversion-costs-2)

`mtg-tools costs-diff` (`crates/mtg-tools/src/costs_diff/`) compares the engine's costs
with this crate. The engine records each spell cast and each non-mana ability activated
once its total cost is determined (`crates/mtg-engine/src/costs_export.rs`, plain JSON; the
engine doesn't depend on this crate): the announced choices (the alternative cost paid,
the additional costs announced, X, how each Phyrexian symbol will be paid), each
cost-changing effect that applied with the amount the engine evaluated, the total cost
the engine locked in, the totals it offered for each announcement of the hybrid halves,
the spell's mana value on the stack, the greatest X it offered, the payer's resources as
the payment begins (life, mana pool, hand, graveyard, permanents with their mana
abilities) and the engine's payment (the mana abilities it activated with the mana each
made, what convoke, improvise and delve took, the objects tapped, sacrificed,
discarded and exiled, the life paid, the mana spent and left). `model.rs` translates a
record into this crate's model: the cost changes become effects applying to that spell or
ability with their amounts fixed (`Count::One`/`Count::Fixed`), the objects a cost part
may take are named by a tag the export adds to their subtypes (the engine evaluates the
filters), and the alternative and additional costs become the card's own. The comparison
(`mod.rs`):

- every concrete total the engine's total stands for (each hybrid symbol either half, each
  Phyrexian symbol whose payment wasn't announced either way) must be one this crate
  reaches over the announcements the engine left open and every order of reductions
  (`all_spell_total_costs`, `all_ability_total_costs`);
- the order of reductions: the player may apply them in any order (CR 601.2f, reading 1),
  so when the orders give different totals the engine asks, with the cheapest total as the
  default. The default is compared: the engine's cheapest total before the ways of paying
  hybrid and Phyrexian symbols are announced, paid the cheapest way, must leave no more
  mana than the cheapest total this crate reaches over every announcement and order. A
  spell or ability whose player chose a dearer order isn't compared here;
- the hybrid halves offered: the player announces the nonhybrid equivalent of each hybrid
  symbol (CR 601.2b) before the total cost is determined (601.2f), so for every
  announcement of the halves, the cheapest total this crate reaches must be one of the
  totals the engine lets the player choose from by announcing the halves (the record lists
  them all before any minimum total cost, and the comparison raises them to it). Not
  checked when the cost also has Phyrexian symbols and a reduction by mana symbols
  applies;
- the mana value on the stack;
- payability: the engine's own check (optimistic by design: only "unpayable" for a cost
  this crate can pay disagrees) and whether it paid, against `can_pay`; a failed payment
  this crate could make is checked again with the engine's convoke, improvise and delve
  choices kept (the player's choices may leave the rest unpayable, CR 734.1);
- the greatest X offered: X one more (recorded with the cost changes the engine applies at
  that X) must be one this crate can't pay, unless the engine's own check of the targets,
  the prohibitions and the text's bounds on X rules it out;
- the engine's payment replayed through this crate's decisions (`pay` with a policy that
  answers as the engine paid, backtracking over choices the record doesn't pin down, then
  the answers found replayed as `Policy::Scripted`): legal, and the same mana abilities,
  mana spent and left, objects and life. (A permanent's mana abilities that sacrifice it are
  listed last for this crate, which goes through them in order: it may be tapped for mana
  first.)

Resources this crate can't model (mana abilities with other costs or effects, those of
cards in a hand or a graveyard, restricted mana) are left out of the payer's resources and
the record says so: what this crate can pay the engine can then pay too, but not the other
way round, so "paid, but unpayable here" isn't compared on those records. A record with any other construct this crate
doesn't model is skipped with the first one that stops it (counted by reason).
`known.rs` counts apart the disagreements a registered reading explains, re-running this
crate with the reading applied.

```sh
cargo run --release -p mtg-tools -- costs-diff --scenarios          # this crate's test inputs, rebuilt with real cards (also a cargo test)
cargo run --release -p mtg-tools -- costs-diff --games 1000 --seed 1000 --jobs 2
MTG_COSTS_SNAPSHOT=$PWD/target/costsnap cargo test --workspace    # record the engine's tests
cargo run --release -p mtg-tools -- costs-diff --snapshots target/costsnap
# --show N, --dump DIR (each disagreeing record), --state FILE (re-run a dumped record), --show-known, --quiet
```

The findings and the readings compared are in `docs/agents/reports/nversion-costs-2.md`.

## Ruling notes

No ruling consulted contradicts the CR or Oracle text in a way that changes what this model
does, so nothing was added to `docs/RULING_DISCREPANCIES.md`. One wording note: 149 rulings
of 2021–2026 (Reckless Charge's of 2021-03-19 among them) gloss flashback as “You may cast
this card from your graveyard by paying [cost] rather than paying its mana cost”, without
702.34a's "if the resulting spell is an instant or sorcery spell", which 64 rulings of
2025–2026 quote (Snapcaster Mage's of 2025-06-06). Each of the 149 is on an instant or
sorcery card, or on a card or plane that gives flashback only to instant and sorcery (or
Lesson) cards, so the gloss never decides anything differently there; the model follows
702.34a.

# compile-manual-grammar: compile the 30 grammar-only hand-written cards (G1)

Item 1 of docs/agents/compile-manual-plan.md (section 5). Written Dec 2, 2026 from the plan's row and its
section 6 table. Effort: implementer high, reviewer max.

SCOPE: the 30 cards of group G1 (plan section 3): their hand-written text needs only patterns and small grammar
on constructs the AST mostly has already. For each card: make its hand-written block compile, delete
`crates/mtg-engine/src/cards/<file>.rs` (and its `KeywordRules` impl / `card:<Name>:...` customs), keep
`tests/cards/m_<card>.rs` as the behaviour test and strengthen it.

GOAL (the plan's recipe, per card):
1. Probe: `cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw` (the compiler may already take
   parts); `mtg-tools unsupported --text "<text>" --type "<type line>" --ast` for a variant.
2. Compile it as grammar (subject / verb / object phrase / qualifiers composed from phrases.rs, the value and
   condition parsers, the Builder's referents), in new `src/oracle/patterns/<topic>.rs` files where possible, so the
   fix also covers other wordings. Unit-test the grammar on several wordings.
3. Delete the card file; `cargo run --release -q -p mtg-tools -- manual-check` must report nothing.
4. Keep `tests/cards/m_<card>.rs`. judge-audit-2 (running in parallel) audits these tests as of its start: keep their
   assertions unless they were wrong, and list every assertion changed (and why) in the report. Strengthen where
   the compiled form could differ from the manual one (e.g. targets, timing, LKI).
5. Round trip: the compiled abilities must render (`docs/ROUNDTRIP.md`; the Oracle round-trip check audits every
   compiled card; manual blocks used to be reported as "manual").
6. Incremental every-card refresh for the compiled cards (CLAUDE.md "Incremental refresh": names file, `--names`,
   `verified --fuzz-from docs/verified-cards.tsv ... --write`), then `card-coverage --write docs/CARD_COVERAGE.md`.
   Report each card's tier before and after.

NEW CONSTRUCTS the plan names (G1):
- `Value::Pow` (Mathemagics "2ˣ"; the one planned AST addition: handle it everywhere Value is matched, render it).
- `Sel` either-of-two: "equipped creature or a creature you control named Vecna" (Hand of Vecna), "Exile ~ or up to
  one target creature" (Kaya, Ghost Assassin; `ChooseOne`-style choice made as it resolves).
- "do all of the above" (Multiple Choice: the card's other modes/paragraphs).
- modes that are only target descriptions for an instruction stated once before them (Call Damage Control).
- bulleted die-result table (Celebr-8000).
- keyword-list bonus "+1/+1 if it has flying, +1/+1 if it has first strike, and so on for ..." (Akroma, Vision of Ixidor).
- also named in the plan: "damage doesn't cause you to lose life" (`LifeLossFromDamage`), "the first card"
  (Lifeline), "equip {X} where X is that artifact's mana value" (Bludgeon Brawl), X/Y by attacking status (Snowblind),
  "a color the other isn't" (Dead Ringers), "all share a color" (Common Cause), Volrath's full text (CR 612.6 engine
  support exists), Zabaz's "modular triggered ability" source filter (head compiled, shared with Hardened Scales'
  "that many plus one"), Grip of Chaos ("put onto the stack" trigger + "has a single target";
  `Effect::ReselectTargetsAtRandom` exists).

CARDS (card | file | hand-written block):
- Akroma, Vision of Ixidor | akroma_vision_of_ixidor.rs | At the beginning of each combat, until end of turn, each other creature you control gets +1/+1 if it has flying, +1/+1 if it has first strike, and so on for double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, vigilance, and partner. 
- Archon of Coronation | archon_of_coronation.rs | As long as you're the monarch, damage doesn't cause you to lose life. 
- Bludgeon Brawl | bludgeon_brawl.rs | Each noncreature, non-Equipment artifact is an Equipment with equip {X} and "Equipped creature gets +X/+0", where X is that artifact's mana value. 
- Call Damage Control | call_damage_control.rs | Choose up to two. Return those cards from your graveyard to your hand. • Target artifact card. • Target creature card. • Target enchantment card. • Target land card. 
- Celebr-8000 | celebr_8000.rs | At the beginning of combat on your turn, roll two six-sided dice. For each result of 1, ~ gets +1/+1 until end of turn. For each other result, it gains the indicated ability until end of turn. If you rolled doubles, it also gains double strike until end of turn. • 2 — menace • 3 — vigilance • 4 — lifelink • 5 — flying • 6 — indestructible 
- Common Cause | common_cause.rs | Nonartifact creatures get +2/+2 as long as they all share a color. 
- Dead Ringers | dead_ringers.rs | Destroy two target nonblack creatures unless either one is a color the other isn't. They can't be regenerated. 
- Grip of Chaos | grip_of_chaos.rs | Whenever a spell or ability is put onto the stack, if it has a single target, reselect its target at random. 
- Hand of Vecna | hand_of_vecna.rs | At the beginning of combat on your turn, equipped creature or a creature you control named Vecna gets +X/+X until end of turn, where X is the number of cards in your hand. 
- Jared Carthalion, True Heir | jared_carthalion_true_heir.rs | When ~ enters, target opponent becomes the monarch. You can't become the monarch this turn. 
- Kaya, Ghost Assassin | kaya_ghost_assassin.rs | 0: Exile ~ or up to one target creature. Return that card to the battlefield under its owner's control at the beginning of your next upkeep. You lose 2 life. 
- Lifeline | lifeline.rs | Whenever a creature dies, if another creature is on the battlefield, return the first card to the battlefield under its owner's control at the beginning of the next end step. 
- Magnetic Web | magnetic_web.rs | Whenever a creature with a magnet counter on it attacks, all creatures with magnet counters on them block that creature this turn if able. 
- Mathemagics | mathemagics.rs | Target player draws 2ˣ cards. 
- Melira, the Living Cure | melira_the_living_cure.rs | If you would get one or more poison counters, instead you get one poison counter and you can't get additional poison counters this turn. 
- Mirror-Mad Phantasm | mirror_mad_phantasm.rs | {1}{U}: ~'s owner shuffles it into their library. If that player does, they reveal cards from the top of that library until a card named ~ is revealed. The player puts that card onto the battlefield and all other cards revealed this way into their graveyard. 
- Multiple Choice | multiple_choice.rs | If X is 4 or more, do all of the above. 
- Phyrexian Splicer | phyrexian_splicer.rs | {2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn, target creature with the chosen ability loses it and another target creature gains it. 
- Possibility Storm | possibility_storm.rs | Whenever a player casts a spell from their hand, that player exiles it, then exiles cards from the top of their library until they exile a card that shares a card type with it. That player may cast that card without paying its mana cost. Then they put all cards exiled with ~ on the bottom of their library in a random order. 
- Psychic Rebuttal | psychic_rebuttal.rs | Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may copy the spell countered this way. You may choose new targets for the copy. 
- Pyramids | pyramids.rs | {2}: Choose one — • Destroy target Aura attached to a land. • The next time target land would be destroyed this turn, remove all damage marked on it instead. 
- Pyxis of Pandemonium | pyxis_of_pandemonium.rs | {7}, {T}, Sacrifice ~: Each player turns face up all cards they own exiled with ~, then puts all permanent cards among them onto the battlefield. 
- Quakebringer | quakebringer.rs | At the beginning of your upkeep, ~ deals 2 damage to each opponent. This ability triggers only if ~ is on the battlefield or if ~ is in your graveyard and you control a Giant. 
- Rootwater Shaman | rootwater_shaman.rs | You may cast Aura spells with enchant creature as though they had flash. 
- Snowblind | snowblind.rs | Enchanted creature gets -X/-Y. If that creature is attacking, X is the number of snow lands defending player controls. Otherwise, X is the number of snow lands its controller controls. Y is equal to X or to enchanted creature's toughness minus 1, whichever is smaller. 
- Soul Echo | soul_echo.rs | At the beginning of your upkeep, sacrifice ~ if there are no echo counters on it. Otherwise, target opponent may choose that for each 1 damage that would be dealt to you until your next upkeep, you remove an echo counter from ~ instead. 
- Undergrowth | undergrowth.rs | Prevent all combat damage that would be dealt this turn. If ~'s additional cost was paid, this effect doesn't affect combat damage that would be dealt by red creatures. 
- Volcano Hellion | volcano_hellion.rs | When ~ enters, it deals an amount of damage of your choice to you and target creature. The damage can't be prevented. 
- Volrath's Shapeshifter | volraths_shapeshifter.rs | As long as the top card of your graveyard is a creature card, ~ has the full text of that card and has the text "{2}: Discard a card." 
- Zabaz, the Glimmerwasp | zabaz_the_glimmerwasp.rs | If a modular triggered ability would put one or more +1/+1 counters on a creature you control, that many plus one +1/+1 counters are put on it instead. 

ALSO (plan section 1 and 5):
- Rewrite the policy in `crates/mtg-engine/src/cards/mod.rs` and CLAUDE.md "Hand-written card abilities": the
  registry is a staging area to be emptied (user, Nov 4: every `ManualAbility` becomes compiler-supported and the hooks
  the hand-written cards added become constructs any card can use); a new one-off may still be hand-written
  temporarily, with a reason, but each needs a follow-up item; "compile first" now applies to one-off constructs too.
- Regenerate `docs/agents/items/MANUAL.texts.tsv` from `cards::all()` (card, face, text, reason, group from the plan's
  section 6), or retire it, saying which.
- Hook doc comments in `kw/mod.rs` that hard-code a G1 card go when its hook goes.

CARDS LEFT MANUAL: allowed only when compiling the card turns out to need an engine construct beyond this item's
scope (then it moves to the right later item of the plan: say which and why, in the report and in this file's STATUS).

RULES: the m_<card>.rs tests already cite the CR and rulings; keep citations accurate for the compiled form. Every
judgment call goes in the interpretation register (docs/interpretations/, `interp!`), even one that only extends an
existing behaviour by analogy; before calling anything provisional because "no ruling covers it", check every ruling
of the cards involved, of every date, in data/rulings.jsonl.gz. Regenerate with `mtg-tools interpretations --write`
if the register changes.

FILES THIS ITEM OWNS: the 30 card files (deleted), their tests/cards/m_*.rs, new src/oracle/patterns/*.rs files,
`Value::Pow` in ability.rs (+ eval/render), cards/mod.rs policy text, CLAUDE.md policy paragraph,
docs/agents/items/MANUAL.texts.tsv. Item 2 (`compile-manual-rule-statics`, G2) may run in parallel: it owns
`StaticEffect::Rule(GameRule)`, layers.rs statics and the G2 cards; don't touch those.

STATUS (review, Dec 2, landed): done. All 30 G1 texts compile as grammar and their 30 files in `src/cards/` are
deleted: `manual-check` reports 126 hand-written abilities (123 cards), 0 problems; no card was left manual. The
`m_<card>.rs` tests stay as the behaviour tests.

What landed:
- Patterns (`src/oracle/patterns/`): damage_doesnt_cause_life_loss, poison_counter_limit, keyword_trigger_counters (on
  counters_resources_replace), enchant_qualifier (and the "[kind] spells [qualifier]" form in spells_phrase),
  share_a_color_groups, full_text_of (and the "top card of your graveyard is a [quality] card" condition),
  becomes_type_with_x, conditional_x_y, target_description_modes, all_of_the_above, effect_doesnt_affect,
  copy_spell_grammar ("the spell countered this way") with the spell-mastery follow-up join, damage_of_your_choice,
  cant_become_monarch, bonus_per_keyword, die_result_table, put_onto_stack, either_subject, restrictions_combat
  ("block that creature"; groups described by counters), exiled_with_to_bottom, triggers_only_if_zones,
  choose_damage_replacement, source_or_target, owner_shuffles_and_reveals, keyword_chosen_as_cost,
  next_time_destroyed, turn_face_up_exiled; "the first card" in `effects::object_ref`; "Nˣ" in
  `phrases::parse_number`; "Pay N life for each [thing]" and "Pay N life or {M}" costs in `oracle/costs.rs` (this
  also fixed Tornado and Tidal Control, compiled wrongly before). A pool-wide comparison of every card's compiled AST
  before and after (review) found no other card changed.
- Constructs: `Value::Pow` (capped at 2¹⁶, register `power-value-capped`), `Among::SharedColors`,
  `kw/put_onto_stack.rs` (trigger), `kw/resolving_object.rs` (conditions "a triggered ability of keyword K is
  resolving", "an ability of this source is resolving"), "defending player" in a continuous effect on an attacking
  creature = the player that creature attacks (CR 508.5, 508.5a; `Game::defending_player_for`). Review: the
  target-description modes now gather their targets (`MODE_TARGETS`) and perform the instruction once, so Call
  Damage Control returns its cards together (one event, CR 608.2f), as the hand-written definition didn't.
- Renderer: `render/one_off_terms.rs` and small hooks; every compiled G1 ability renders back to its Oracle text
  (review: Possibility Storm's, via "from their hand" and the optional "they" of its last instruction).
- Register: `rule-modifying-requirement-follows-its-description` (decided in review: CR 611.2c, 613.11 and the
  Predatory Rampage and Awe for the Guilds rulings; judge-audit-2 fixed the same error in the hand-written definition
  meanwhile, and the landing merge kept the compiled card with judge-audit-2's two tests), `choice-in-an-activation-cost-is-made-with-the-modes` (provisional),
  `comparison-with-an-illegal-target-fails` (provisional, added in review: Dead Ringers with one illegal target
  destroys nothing), `power-value-capped`, `ability-damage-cant-be-prevented-while-it-resolves`;
  `unbounded-number-ceiling` extended. Akroma's partner ruling is logged as outdated in part (the CR effective
  2026-01-16 made friends forever a partner—[text] ability) and its friends-forever part exempt
  (`docs/rulings-exemptions/partner-variants.tsv`).
- Tools and policy: `mtg-tools manual-list [--write]` regenerates `MANUAL.texts.tsv` (126 texts; groups from the
  plan's section 6: G2 22, G3 20, G4 18, G5 39, G6 17, G7 5, G8 5). The policy in `cards/mod.rs` and CLAUDE.md is
  rewritten (a staging area to be emptied; a new one-off only temporarily, with a reason and a follow-up item; compile
  first, one-offs included).

Tiers (docs/verified-cards.tsv, before → after): verified before and after: Akroma, Common Cause, Dead Ringers, Grip
of Chaos, Mathemagics, Psychic Rebuttal, Pyramids, Snowblind; round-trip → verified: Magnetic Web; compiled →
verified: Archon of Coronation, Bludgeon Brawl, Call Damage Control, Celebr-8000, Hand of Vecna, Jared Carthalion,
Kaya, Lifeline, Mirror-Mad Phantasm, Phyrexian Splicer, Possibility Storm, Pyxis of Pandemonium, Quakebringer,
Rootwater Shaman, Soul Echo, Undergrowth, Volcano Hellion, Volrath's Shapeshifter, Zabaz, and outside G1 Tornado and
Tidal Control; compiled before and after: Melira, Multiple Choice (round-trip gaps in their other abilities, below).
28 of the 30 verified. Coverage: verified 19,839 → 19,864; round trip 28,620 → 28,650; hand-written 153 → 123 cards,
156 → 126 texts.

Left, and where it goes:
- Round trip of the cards' other, already compiled abilities: Melira's "Exile Melira: Choose another target creature
  or artifact. When it's put into a graveyard this turn, return that card ..." renders as "Whenever ... dies this
  turn"; Multiple Choice's "scry 1, then draw a card" and "They return a creature they control" render as two
  sentences and "the chosen player returns". Round-trip work (gaps-inventory).
- Grip of Chaos doesn't see a copy of an activated or triggered ability put onto the stack (no event marks it;
  `copy.rs` emits `SpellCopied` for spells only). The hand-written definition had the same gap. Item 5
  (`compile-manual-triggers-memory`), which adds the "put onto the stack / targets chosen" triggers.
- Lifeline when every creature dies at once: the engine checks a dies trigger's intervening "if" against the game
  after the event, so the ability doesn't trigger, where its 2010 ruling has it trigger (looking back) and do nothing
  on resolution; the outcome is the same (nothing returns). Engine-wide (look-back of intervening-"if" conditions
  about the game state, CR 603.10a, 603.4): gaps-inventory.
- Found by the review's AST comparison, not this item's: Wonderscape Sage's compiled condition lists the nonbasic land
  types in hash-set order, different in every process (`referents_values_5.rs`, `subtype_lists().land`); the same
  condition, but its AST and anything fingerprinting it differ between runs (gaps-inventory).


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

STATUS: (filled in by the reviewer when it lands)

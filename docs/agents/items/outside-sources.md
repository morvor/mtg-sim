# outside-sources: compare the engine with what others say (one section per session)

WHY and evidence: docs/agents/reports/data-sources-dec24/ (README.md first, then the file named in each section). Rules for every section:
- Derive the right answer from the CR in data/, the Oracle texts and the rulings **before** reading the source's answer or running the engine. Never fit an expected value to the engine.
- A difference is a lead: the engine wrong (fix it generally, with a test), the source wrong or outdated (a dated reason; `https://api.academyruins.com/cr/trace/<rule>` gives a rule's
  edits), or open (research, then a provisional entry). Never change a reading the user decided: report the evidence first in your report.
- Public repositories: `add_repo` with read access, clone outside this repository. Raw data, player names and others' texts are never committed; describe in our own words and link. MIT, 0BSD and
  Apache-2.0 code or data may be translated with its notice kept; Forge's (GPL-3.0) never. At most one request every 3 seconds per site; a refusal, by robots.txt or in answer to a request, is final.
- Record what was compared, item by item, in an index (as docs/rulesguru/index.tsv: id, status, test, note), so that nothing is done twice. Reviewer at effort max.

## xmage-tests-1 (C, section 5): a translator for XMage's tests
`magefree/mage`, `Mage.Tests/src/test/java`: 9,496 tests in a small regular vocabulary (`addCard`, `castSpell`, `attack`, `block`, `setChoice`, `addTarget`, `setStopAt`, `assert...`). Build
`mtg-tools xmage-tests <checkout>`: read each test, play it with `TestGame`'s machinery, compare every assertion; classify passed / failed / can't translate, with the construct that stops it. Then triage
the failures of the first 1,000 that translate. Skip `@Ignore`d tests. gorge-compliance's `cmd/xmageport` did this for another engine (Apache-2.0): read its method and its `known_bugs.tsv` first. Later sessions: the rest.

## xmage-tests-2 and on: the rest of XMage's tests
xmage-tests-1 (Dec 24, its review Dec 25) built the tool and triaged the first 1,000 tests played (`docs/xmage-tests/README.md`). Left, in this order:
1. The 156 rows with status `fail` in `docs/xmage-tests/index.tsv`, 107 classes; the largest: SpellskiteTest 7, CopySpellTest 5, ProfaneTransfusionTest 4, FeatherRadiantArbiterTest 4. Many failures come
   from the harness (a question answered with another's answer), so begin with the trace; many of the others were bugs of ours. Run `--index` first: it keeps the triaged rows. Known so far:
   - The runner, a block tried on purpose though it isn't allowed: where no block at all is allowed the engine asks nothing, and the runner says "never did ... block". Note it as `open`, as it is where some
     other block is allowed, then rerun the two rows triaged for it (DoctorStrange..., TranswarpHubTest). Probably the same: MasterOfThePearlTrident, PhantasmalImage (testCopiedFlyingWorks),
     AttackRequirement, CanBlockOnlyFlying 2, ElvishChampionForestwalk, MishraDomination, Gravecrawler 2, JasmineBoreal 2, TauntFromTheRampart, ImmortalObligation, KangDynasty (chapter III).
   - The runner, attacks: declaring one pays Ghostly Prison's cost (CantAttack 3), and a declaration over the limit is refused whole, where XMage drops the attacker too many (AttackLimit 3).
   - The runner, {U/P}: XMage's player pays 2 life unless told otherwise, ours mana: SpellskiteTest, PhyrexianManaTest 3, PhyrexianMetamorph 2, Thragtusk 2, CathedralMembrane 2, SacredGround.
   - The runner, what a test means: which face (DreamDevourer 3, EtherealValkyrie), a legend by the beginning of its name (MultipleAsThoughEffects, CleverImpersonator), "swampwalk" (LoosingAbilities,
     ChooseOne), colors (BecomesColorEffect 2), mana in any combination (GoblinClearcutter 2, OrcishLumberjack, GrandWarlordRadha), a Saga set up on the battlefield (BecomesCreatureTargetEffect), a spell
     to cast "while X isn't on the stack" though another ability is (JourneyToNowhere, triaged), and the targets of a copy, which XMage asks one by one (FeatherRadiantArbiter 4).
   - ProfaneTransfusionTest: the Oracle text makes a Horror, so its name is "Horror Token" (111.4), not "Phyrexian Horror Token"; compare the rest by hand.
   - TokenLimitTest 2 and AcademyManufactorTest: XMage's own limit of 500 tokens. TwoFacedLandAllowedTest: its only check comes after the game has ended.
   - A reading to research: "if no spells were cast last turn" on the first turn of the game (TransformTest#testNoSpellsCastLastTurnTransformDoesNotTriggerTurn1; probably also #testMoonmistHuntmasterDressdown,
     ModalDoubleFacedCardsTest#test_Single_Moonmist..., FlameheartWerewolf, SageOfAncientLore, SurviveTheNight). Nearest entry: `since-your-last-turn-ended-without-a-last-turn`.
   - Another: LadyLokiAgentOfChaosTest#test_NoNonlandCard_NoDamage: what the difference is when no nonland card was exiled (107.2: 0 in place of the number that can't be determined, or 0 as the result?).
2. What stops the others, by tests gained: the base classes with other seats (CardTestCommander4Players 213, CardTestMultiPlayerBase 169, CardTestCommanderDuelBase 128) and with AI help (461, many of
   which only let the AI answer one question); `runCode` (152), `getPermanent` (148) and `currentGame` (119) with their own Java; custom cards and effects (218); names written without their accents (18).

## parun-scenarios-1 (C, sections 1-2): Parun's scenarios
`parun-mtg/parun`, `data/scenarios` (42,132 files; format in its README). `mtg-tools parun-scenarios <checkout>`: the same runner behind a second reader. Triage by rule area; an AI wrote most of
them, so expect wrong ones. Start with those citing the CR on layers, replacement, copies, combat and team variants. Report how many translate, agree, differ, and why.

## other-engines-bugs-1 (C, section 6; D, section 3)
1. `adams-shaun/gorge-compliance`: `docs/upstream-bugs.md` and the verdicts with status `xmage_wrong` or `gorge_wrong`: does our engine do the same? A test for each behaviour no test of ours pins.
2. Magic Online's patch notes, https://www.mtgo.com/news/ (weekly, Oct 2022 on; about 250 fixes stating a behaviour): the same.

## wizards-answers-1 (D, section 2): the rules team's public answers
The three accounts through Bluesky's public API (no account needed). (1) Every register entry, provisional and decided: search the posts for its cards and its words; add what they say, with link and date, to its Why.
(2) The two findings of README.md: an investigator and a skeptic each. (3) The remaining testable answers, about 390, as tests. Statements made off the cuff are strong evidence, not rulings.

## question-sets-1 (B, sections 1-3): Name the Rule and No Mercy
110 and 64 questions, whole. Extend rulesguru-1's index, macro and coverage command to several sources (one macro naming the source) instead of adding a macro for each. Then question-sets-2 and on: the Stack Exchange dump
(archive.org; 1,279 questions whose answers quote only current rule text first), leaving out what RulesGuru has.

## turing-machine-1 (C, section 3): the forced game
Build the paper's position directly, run it for hundreds of steps, and compare with a small simulator of the (2,18) machine after each: every token's type, size, color, controller and tapped state. Check each card's current Oracle text
against the paper's (2018 wording) first. The game runs on its own test, bounded to about a minute.

## seventeen-lands-1 (A, sections 1-2): Arena's costs, triggers and combats
1. `cards.csv` and `abilities.csv` as further id maps for `arena-replay`; run the 230 logs again. 2. `mtg-tools lands17`: per card over many games, the mana totals paid against those the engine can reach; triggers missing on either
side; attacks and blocks the engine would refuse. The 16 files under 5 MB first. Attribution: 17lands, CC BY 4.0.

## card-votes-1 (C, sections 1, 7, 8)
Parun's, phase.rs's and mtgish's structured cards beside Forge's in the static comparison: only fields where two or more unrelated sources disagree with us. Check each licence in its repository first; read at run time only.

## Later, as trials
Forge Commander logs (A, section 4), mage-bench games (A, section 3), about 200 Commander Spellbook combos (C, section 4), Wagic's 719 tests (C, section 9), the judge forum and Cranial Insertion (B, sections 4-5).

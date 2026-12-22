# register-sweep-6: every behavioral difference written since Dec 4 16:27 registered or fixed

Work item `register-sweep-6` (docs/agents/items/register-sweep-6.md), Dec 10, 2026. Same method as
register-sweep-5 (docs/agents/items/register-sweep-5.md and its report).

## Scope and method

"Written since Dec 4 16:27" is measured against `51ecd499` (items: register-sweep-5, 2026-12-04 16:26:57
UTC), register-sweep-5's base; the next landed commit, register-sweep-5's `dba7d95c` at 16:59:01, is in the
window. Every commit of the landing branch's history at this item's base (`dbd6066d`) dated after 16:26:57 is in
`51ecd499..dbd6066d` (34 commits with the merges, the earliest `dba7d95c`), and that range has no commit dated
before it (`git log --since` against the range: the only commits of the branch's history dated after 16:00 and not
in the range are `51ecd499` itself and two of 16:03 and 16:10). Four of them don't descend from `51ecd499`: the layers.rs
sample's `a181fdc6`, `42dc0716`, `aacda50f` and `f87cb1d9` (Dec 4, 18:57 to 20:18), whose branch was based on
`25eea602` (15:46:47), an ancestor of `51ecd499` (checked with `git merge-base --is-ancestor`); they are in the
window by date and in the range, merged at `09e17b78` and `8fda27d1`. `git diff 51ecd499 dbd6066d` on the five
sources the brief names:

- docs/agents/items: mutation-2 (+110/−2: the progress bullets of the casting.rs, layers.rs and combat.rs fresh
  samples, and the "Next" line), triggers-fixes-3 (+32, its brief), register-sweep-6 (+40, this item's brief);
- docs/agents/reports: register-sweep-5.md (+688), that item's own report, left out as register-sweep-5 left out
  register-sweep-4's, but for the passages the brief names: its "Remaining" and "Left" ones (its "Remaining",
  "Handed over" and "Judgment calls this item made"), read and swept below;
- docs/MUTATION.md: +733: the table's three rows and the fresh samples of layers.rs, casting.rs and combat.rs;
- docs/agents/engine-gaps.md: +151/−3: the marks on triggers-fixes-2's "Left" and its review's, "Handed over by
  register-sweep-5", "Done by triggers-fixes-3";
- docs/agents/yield.tsv: 5 rows (Dec 4 and 5: the layers.rs sample, register-sweep-5, triggers-fixes-3, the casting.rs
  and combat.rs samples).

The 1,031 added lines of the four sources other than the two sweep documents were read whole, and each line with
"Remaining", "Left", "Not done", "Found, not fixed", "not fixed", "unless noted", "deviation", "approximation",
"reading", "we chose", "engine limit", "conservative", "equivalent", "today's cards", "latent", "provisional",
"judgment", "no card", "left as", "stays" or "checked" (113 lines) was read again in its passage, with every
classified survivor of the three mutation samples and every block of a "Review", "Not fixed", "Left" or
"Checked" section. For each behavior a passage names, the register, the tests and the code were checked, and
where the passage didn't say what the engine does, a scratch probe ran it: a test file not committed
(`tests/zz_probe_rs6.rs`) that compiles the 32,111 cards of docs/verified-cards.tsv (35 of them unsupported) and
dumps their abilities as JSON, searched for the delayed triggered abilities about a batch of events (15), the
delayed abilities that trigger once and have a condition (74 cards: 9 with an intervening "if", 65 with a
condition that is part of the event or picks the step), the 2,533 trigger conditions that may look back in time
with the forms they read, and the activated abilities whose costs use X in a part other than mana (123 cards);
and searches of the Oracle texts in data/oracle_cards.jsonl.gz ("must be blocked", "next ... , if").

Every register entry added or changed since `51ecd499` was found by parsing each register file at `51ecd499` and
at this item's base and comparing them entry by entry, field by field (0 added, 0 removed, 7 changed: three
decided, `default-numbers`, `requirement-search-budget` and `put-onto-the-battlefield-flipped-any-card`, and four
provisional, `lookback-intervening-if-sees-the-board-before`, `if-you-dont-pay-as-unless-in-loops`,
`range-combat-conditions-combined` and `range-damage-received-events`), and again at each of the 7 non-merge
commits that touched docs/interpretations/ in the window, against its parent: no entry was changed and changed
back, and none was added or removed in between.

Outcomes, as register-sweep-5's:

- **registered**: a new register entry (provisional, CR quoted verbatim, every ruling of the cards involved quoted
  with its date, the alternatives), pinned by a test citing it;
- **cited**: an existing entry already registers the behavior and a test pins it;
- **fixed**: a plain bug, fixed here with a regression test, or by the item itself or a later one;
- **gaps**: a plain bug (the CR, Oracle text or a ruling settles it) not fixed here, confirmed listed in
  docs/agents/engine-gaps.md (the new section "Handed over by register-sweep-6" lists those this item confirmed);
- **none**: no difference: a plan or brief, wording or rendering, tooling, a compile scope, no card that can reach
  it, or a behavior the CR or a ruling settles and the engine follows (the reason is given).

## Part 1: known, not yet settled

1. **The casting.rs sample's "found, not fixed"** (docs/MUTATION.md, "casting.rs (fresh sample)", and its review):
   - `can_play_land_now` is dead code: no caller in the workspace (the sample's `574:37`; `git grep` finds it only
     in its definition and the docs). Deleted (`fb0f8824`); its comment's CR 805.4c (each player on the active team
     may play a land) moved to `land_play_available`, which `Game::is_active_player` already gives it. → **fixed**.
   - An activated ability's offered X wasn't narrowed by the parts of its cost other than mana: Martyr of Spores
     ("{1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature gets +X/+X until end of
     turn.") with one green card among three in hand, a Forest and Grizzly Bears was offered X up to 6
     (`activation_costs::x_bound`: the objects and counters that could pay such parts), and an X it couldn't pay was
     refused as the cost was paid. Small, so fixed (`fb0f8824`): when parts of the cost other than mana use X, the
     greatest X offered is the greatest at which the cost (with the alternative cost announced, if any, and the
     mana payable by tapping instead) could be paid, an optimistic check at each value from the old bound down,
     with the ability's condition on X (`Game::activate_inner`); the default (the least payable value) is
     unchanged. A plain consequence of CR 601.2h ("Partial payments are not allowed. Unpayable costs can’t be
     paid."), which 602.2b ("The remainder of the process for activating an ability is identical to the process
     for casting a spell listed in rules 601.2b–i. ...") applies to abilities: a greater value can only lead to the
     activation being reversed (733.1), as the spell path already rules out with `spell_x_feasible`
     (`default-numbers`: "it rules out only values that can't work"). Martyr of Spores's three rulings
     (2006-07-15: "A card that’s already revealed for another cost or because of an effect can be revealed to pay
     this cost.", "Each card that’s revealed to pay the cost remains revealed until the ability leaves the
     stack." and "If one of the cards that’s revealed to pay the cost leaves its owner’s hand before the ability
     resolves, it stops being revealed, but the value of X is not affected.") say nothing against it. Test
     `martyr_of_spores_is_offered_x_up_to_the_green_cards_it_could_reveal`
     (`tests/cr/r602_002b_activated_ability_x_offered.rs`: with one and with two green cards among three or four
     cards in hand, X is offered up to 1 and 2, paid and resolved); with the fix reverted it fails (offered 6).
     The default-numbers entry (decided) says so, with its Code and Tests lines. → **fixed**.
   - Found by the review with it (the fix narrows down from `activation_costs::x_bound`, so the offered X can reach
     the greatest payable value only if that bound does): the bound took the mana, the objects and the counters on
     permanents only, not what else a part that uses X pays with. "Pay X {E}" compiles to a payment of the player's
     counters, which `Game::x_bound_of_parts` (the spell path's bound) also counted as counters on permanents, so
     Chthonian Nightmare ("Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return
     target creature card with mana value X from your graveyard to the battlefield. Activate only as a sorcery."),
     with ten energy, Grizzly Bears and Ulamog's Crusher (mana value 8) in the graveyard and nothing else, was
     bounded by the three objects: no value made the Crusher a target, so `can_activate` refused the ability
     although X = 8 could be paid (CR 107.3a; 602.2b; its rulings of 2024-06-07: "Energy counters are a kind of
     counter that a player may have. They're not associated with any specific permanents." and "If an effect says
     you get one or more {E}, you get that many energy counters. To pay one or more {E}, you lose that many energy
     counters. You can't pay more energy counters than you have. ..."). A plain bug, reached by verified cards
     (Chthonian Nightmare, HELIOS One; also Sphinx of the Revelation), small, so fixed (`e8f58a53`): `x_bound` also
     takes each part's own bound from `x_bound_of_parts` (the player's counters of that kind, now, for "Pay X
     {E}"; life; library; what "waterbend {X}" can tap: Katara, Water Tribe's Hope's bound could fall below the mana
     plus the untapped artifacts and creatures, with a mana rock that makes two and an empty hand and graveyard). Test
     `chthonian_nightmare_is_offered_x_up_to_the_energy_it_could_pay` (same file: offered up to 10, X = 8 paid, the
     Crusher returned); with `x_bound` as before (one build) the activation is refused. Of the 123 cards whose
     activated abilities use X outside mana, the raise reaches five (the three "Pay X {E}" cards, Katara, Krumar
     Initiate's "Pay X life", which its {X} mana bounds anyway); the rest take the bound they had. `default-numbers`
     says so. → **fixed** (the review).
   - An uncapped "blight X"-like part keeps the practical bound of 20 (the review's "An uncapped part with no limit
     of its own still gets the practical bound"): `x_bound_of_parts` gives a part with no limit of its own the
     spell's "X can't be greater than ..." or else the greater of the mana available and 20, for the greatest X
     offered and the default, where the player may choose any X (CR 107.3a: "the controller of that spell or
     ability chooses and announces the value of X as part of casting the spell or activating the ability"). No
     card: Soul Immolation is the pool's only spell with "blight X" (CR 701.68a: "To “blight N” means to put N
     -1/-1 counters on a creature you control."), and it has a cap. It isn't a bug a fix could remove (such a part
     has no greatest value, so a card with one would need the policy to name its default); `default-numbers` now
     calls it an engine limit, and it's listed (item 1 of "Handed over by register-sweep-6"). → **gaps**.
2. **triggers-fixes-3's "Left"** (engine-gaps.md, "Done by triggers-fixes-3"; the register entry
   `lookback-intervening-if-sees-the-board-before`'s engine limits; the brief's four):
   - An ability that starts to function or wait within the events (after the zone change that would have kept the
     appearance) doesn't have it, and a batch's events use the appearance of its first zone change that kept one.
     Not readings: CR 603.10 has the game look back "using the existence of those abilities and the appearance of
     objects immediately prior to the event". Latent, by the code: a move of several objects at once takes one
     look-back snapshot before any of them moves (`Game::move_objects`, `lookback_snapshot`), keeping the
     appearance whenever a triggered ability that can look back and needs it functions, or a delayed one waits;
     so an ability that existed before the events, which is what 603.10 lets trigger, makes the batch's first move
     keep it. A difference needs one that began to function between two moves of one batch, which under 603.10
     doesn't trigger on those events at all; it could show only where `check_batch_triggers` takes the abilities of
     every move's snapshot in the batch (a nearby limit of the same kind, noted with it). No card known
     (triggers-fixes-3; no probe run here). Listed (item 2). → **gaps** (both, one tag).
   - `reads_other_permanents` blind spots (`lookback_reads.rs`): the appearance is kept for a trigger condition that
     reads other permanents only when the condition has one of the listed forms, by its serialized variant names;
     another permanent read through any other form (a filter matched against another object, say) would be read as
     it is after the event (CR 603.10). Latent: of the pool's 2,533 trigger conditions that may look back (printed
     and delayed; 801 of them keyword-defined, which count as able to), the lists flag Kraven the Hunter's, Syr
     Vondam, Sunstar Exemplar's, Fight for the Throne's and Stolen Uniform's, and every other one reads only the
     event's object, the source (its zone, its chosen type, what it's attached to: Scythe of the Wretched,
     Unscythe, Killer of Kings and Vampiric Embrace's "dealt damage this turn by [the equipped or enchanted
     creature]", whose Equipment or Aura stays attached to the creature's old object until the state-based action
     unattaches it, after the triggers are detected; Curse of Clinging Webs' and Curse of Vengeance's enchanted
     player), the event's history, or players. Listed (item 3). → **gaps**.
   - A once-only batch ability taking the first group without its controller choosing: a plain bug. CR 603.7b: "If
     its trigger event occurs more than once simultaneously and the ability doesn’t have a stated duration, the
     controller of the delayed triggered ability chooses which event causes the ability to trigger."
     `delayed_batches::triggered_by_batch` kept the first group that met the intervening "if" (`ready.truncate(1)`
     for `d.once`); small, so fixed (`fb0f8824`): with more than one such group its controller chooses, labeled by
     the object or player the group is for, as `Game::fire_once_delayed` does for one matched event by event
     ("one or more opponents each", `BatchPer::AnyPlayer`, still triggers once for the first group, as for
     printed abilities). Latent: the pool's 15 delayed batch abilities all have a stated duration ("this turn",
     "until your next turn"). Test `a_once_only_delayed_batch_ability_triggers_for_the_group_its_controller_chooses`
     (`tests/cr/r603_007b_once_only_delayed_batch.rs`: a hand-built "The next time a creature you control deals
     combat damage to a player, you gain that much life" grouped per creature; Grizzly Bears and Hill Giant hit P1
     at once; P0 is asked once, with two options, and gains 2 or 3 as chosen); with the fix reverted it fails (not
     asked). Found with it, the same kind of plain bug in the same code: such an ability was used up by a group whose
     event wasn't entirely within its controller's range of influence (CR 801.7: "A triggered ability doesn’t
     trigger unless its trigger event happens entirely within the range of influence of its source’s controller."),
     its trigger then dropped as out of range by `check_batch_triggers`, where one matched event by event waits for
     the next one (`fire_once_delayed` checks the range first); now groups outside the range are left out before
     one is chosen (`cf60ccfd`). Latent likewise. Test
     `a_once_only_delayed_batch_ability_isnt_used_up_by_an_event_partly_outside_range`
     (`tests/cr/r801_delayed_trigger_range.rs`: five players, range 1; P1's Grizzly Bears, within P0's range, deals
     damage to P2, outside it: no trigger, still waiting; then to P4, within it: triggers, once); with the fix
     reverted it fails (used up). A second test there, a creature dying outside the range, passes either way (the
     condition doesn't see that creature, CR 801.11) and is kept as the batch counterpart of the file's
     event-by-event test. → **fixed**.
   - Seen with the last one, in the same register sentence and engine-gaps.md passage ("a delayed ability that
     triggers only once is used up only by a group that meets it"): whether a delayed triggered ability without a
     stated duration whose intervening "if" is false when its trigger event occurs is used up. The engine keeps it
     waiting, event by event (`detect_triggers` spends one only for "at the beginning of the next [step]", a step
     that can't begin again) and for a batch alike; 603.7b ties its one trigger to "the next time its trigger event
     occurs" and 603.4 separates the event from the condition ("When the trigger event occurs, the ability checks
     whether the stated condition is true. The ability triggers only if it is; otherwise it does nothing."), so a
     reasonable judge could have the next occurrence use it up. No ruling addresses it, and no card in the pool can
     show it: of the 9 cards whose once-only delayed abilities have an intervening "if", 8 are "at the beginning of
     the next [step], if ...", and Xira, the Golden Sting's "When that creature dies, if it has an egg counter on
     it, ..." has an event that occurs at most once (the other once-only delayed abilities with a condition, on 65
     cards, have it as part of the event or of which step begins: Dynaheir, Invoker Adept's "When you next
     activate an ability that isn't a mana ability this turn by spending four or more mana to activate it",
     Lagrella, the Magpie's "this way").
     Registered provisional: `once-only-delayed-trigger-waits-past-a-false-intervening-if` (in full below), pinned
     by two hand-built tests (event by event, "When a creature dies, if you control an artifact, you gain 5 life":
     the first death without an artifact doesn't trigger it, the next one after Memnite entered does, once; and a
     batch, "the next time one or more sources deal damage to an opponent, if you control an artifact, you gain
     that much life", with three Shocks). → **registered**.
3. **The combat.rs sample's `requirement-search-budget`.** The brief calls it provisional; it is decided: a
   deviation accepted by the user on Nov 18 ("Decided by the user, Nov 18 (accepted as recommended; on the
   "Revisit later" list in docs/agents/finish-line-plan.md §5)"). The review of the combat.rs sample (Dec 5) changed
   its Decision (the search's bound and the cases tested), its Why (the plan "replace the budget with an exact
   method ... if a real case misses the maximum" met a real case, fixed within the budget by the bound; "whether it
   calls for the exact method is the user's call"), Code and Tests. Checked: the bound is a plain bug fix within the
   decision, not a new reading: CR 508.1d and 509.1c ask for "the maximum possible number of requirements that
   could be obeyed", the bound only cuts branches that can't beat the best declaration found (it stays an upper
   bound: a requirement on an attacker or on a whole declaration counts while a creature still to choose could obey
   it), and the budget, the decision the user accepted, is unchanged; its Decision now says so. Its Affects line
   named only "attacks/blocks each combat if able" effects with declaration-wide restrictions, while the real case
   needed neither a restriction nor a blocker-side requirement: it now also names the requirements no greedy start
   places a creature for, which only the search obeys: on an attacker ("must be blocked if able": Irresistible Prey,
   Gaea's Protector, Joraga Invocation, Predatory Impetus and the rest of the 45 cards that say "must be blocked", 40
   of them in docs/verified-cards.tsv;
   "by a Dalek", Ace's Baseball Bat; "by an Eldrazi", Slayer's Cleaver; "by two or more creatures", Gorm the
   Great) and on a whole declaration (Trove of Temptation's "Each opponent must attack you or a planeswalker you
   control with at least one creature each combat if able"). The revisit (an exact method) is the user's: already
   recorded in docs/agents/finish-line-plan.md §5 and docs/DECISIONS.md ("Dec 5, the review of mutation-2's combat.rs
   sample: a board a real game can have ... fixed within the budget by the search's bound, the exact method not
   built"). → **none** (a plain bug fixed by the item; the text and Affects corrected here).
4. **Decided entries a worker changed or added without the user since Dec 4 16:27** (from the comparison above; no
   decided entry was added):
   - `default-numbers` (decided by the worker of item interpretation-register, Oct 21, and later workers): the
     casting.rs review (Dec 5) added to its Decision that each value is judged as the spell would be with it (its
     mana value includes that X, CR 202.3e: "When calculating the mana value of an object with an {X} in its mana
     cost, X is treated as 0 while the object is not on the stack, and X is treated as the number chosen for it
     while the object is on the stack."; a value with which the proposed spell can't be cast isn't one it could be
     cast with, 601.2e; Reidane, God of the Worthy's ruling of 2021-02-05 and Void Winnower's of 2015-08-25,
     quoted in its Rules field), how "waterbend {X}" is counted (701.67a: "For each generic mana in that cost, you
     may tap an untapped artifact or creature you control rather than pay that mana."), and that a part with no
     limit of its own goes up to the spell's cap, else "to the greater of the mana available and 20 (a practical
     limit, as before)". Checked: each is a plain consequence of the rules it names, or of the spell's own "X can't
     be greater than ...", for the decided policy's "the greatest legal value the spell could be cast with" (the
     Decision now says so, "checked by work item register-sweep-6"); the practical limit is no reading but an
     engine limit with no card (item 1 above; the Decision now calls it that). This item added the ability's offered
     X (item 1), a plain consequence of 601.2h with 602.2b, and its Rules field quotes 602.2b, 601.2h and 733.1.
     → **none**.
   - `requirement-search-budget` (decided by the user): item 3. (Counted there.)
   - `put-onto-the-battlefield-flipped-any-card` (decided): changed in the window by register-sweep-5 itself, which
     made it "Decided by the rules (110.5, 110.5b and 110.5c), a plain consequence of the CR" and whose review
     agreed (register-sweep-5's report, Part 1, item 4, and its Review). → **none**.

   The window's provisional entries: `lookback-intervening-if-sees-the-board-before` was changed by triggers-fixes-3
   and its review (Kraven, the later batch, Vigorous Charge, the once-only delayed batch policy; its Rules field
   added 506.4, 608.2h, 603.7b, 707.10, 702.33d, 608.2c and the rulings of Vigorous Charge, Twincast, Austere
   Command and Syr Vondam) after register-sweep-5 gave it in full; `scripts/check_brief_quotes.py rules-fields`
   found five of Twincast's seven rulings unquoted (the entry said "the others are not about this"), now quoted
   word for word with their date after a marker "(Added by work item register-sweep-6, Dec 10, ...)"; the names
   the script still finds unquoted are inside Oubliette's rulings (Awakener Druid, Kitesail Freebooter) and the land
   type Desert of Wretched Camel's text, as register-sweep-5 found. No Decision or Status changed. It is given in
   full below. The other three provisional entries changed in the window are word for word what register-sweep-5's
   report gives in full (compared by script), as are the two it gave unchanged
   (`entering-counters-after-what-the-effect-says-it-is`, `each-player-shared-damage-counted-once`).

## Part 2: the sweep

### docs/agents/items

- mutation-2, the casting.rs, layers.rs and combat.rs bullets → as docs/MUTATION.md below (the same passages, in
  short).
- mutation-2, "Next: the remaining fresh sample (`SAMPLE_SHARD=1`): `multiplayer/range.rs`." → **none** (a plan;
  see "The range.rs sample" below).
- triggers-fixes-3's brief → **none** (a plan; what it fixed and left is classified under engine-gaps.md below).
- register-sweep-6's brief → **none** (this item's plan; Part 1 follows its list).

### docs/agents/reports

- register-sweep-5.md, "Handed over" → as engine-gaps.md, "Handed over by register-sweep-5", below.
- register-sweep-5.md, "Remaining": "the provisional entries (58) and the deviations await the user" → **none**
  (the user's queue, docs/INTERPRETATIONS.md and docs/DECISIONS.md; no behavior to classify); "the gaps listed in
  "Handed over by register-sweep-5" await an item (Kraven's look-back appearance and Vigorous Charge's intervening
  "if" are reached by cards in scope, the rest by none)" → the two reachable ones **fixed** (triggers-fixes-3,
  `5991957f` and its review, below), the seven latent ones as engine-gaps.md below (still listed, none fixed in the
  window).
- register-sweep-5.md, "Judgment calls this item made" → **none** (that item's own, which its review checked and in
  part reversed: counted in its report).

### docs/MUTATION.md

- The table's three new rows → **none** (counts).
- layers.rs (fresh sample):
  - `801:48`, `Duration::UntilHostLeaves`, never constructed, deleted with its branch → **none** (dead code; the
    review: "A closed item's brief ... still says it exists; left as history", wording).
  - `913:13`, a rule effect "for as long as it has a [kind] counter on it" (Dread Wight's) narrowed to no objects
    when none has the counter (Solemnity), restricting nothing → **none** (equivalent, by the code path, which the
    review confirmed; CR 611.2b: "If the “for as long as” duration never starts, the effect does nothing.").
  - `1840:5`, `key_order`'s tie-break among one object's effects with the same timestamp → **none** (equivalent in
    practice: the implementer's probe over the suite and 300 random-deck games, the review's compile of 32,817 cards,
    every tie commuting); the review's "Latent (no pool card shows it), not fixed: `key_order` breaks one object's
    ties by ability uid, from a process-wide counter ... could tie in another order in another process" → **gaps**:
    not a reading of the CR, which orders effects by timestamp and no further (613.7: "An effect with an earlier
    timestamp is applied before an effect with a later timestamp."; 613.7a: a static ability's effect "has the same
    timestamp as the object the static ability is on"), but the engine's determinism (docs/PROPERTIES.md); latent,
    not small (stable uids for derived abilities); listed (item 4), with the note that a card whose same-object ties
    don't commute would also need a register entry for their order.
  - `2480:12`, a copy exception that makes a copy every creature type (a hand-built Omni-Changeling) → **fixed** (a
    missing test, two tests); the review's "No register entry needed for the noncreature test's "stays without
    creature types once animated"" → **none** (CR 707.9b: "The final set of values for that characteristic becomes
    part of the copiable values of the copy."; 205.3d: "An object can’t gain a subtype that doesn’t correspond to
    one of that object’s types."; Glasspool Mimic's ruling of 2020-09-25: "If Glasspool Mimic isn't a creature, most
    likely because it copied a creature that was only temporarily a creature, it won't be a Shapeshifter Rogue, even
    if it becomes a creature later.").
  - The review's engine bug: a "for as long as" duration naming a permanent the resolution named, other than the
    affected objects and the source (Old Man of the Sea, Zygon Infiltrator, Eriette, the Beguiler, Assimilation
    Aegis, Blade of Shared Souls; Promise of Loyalty's and Immortal Obligation's rule effects), didn't end as that
    permanent phased out (CR 702.26f, 611.2b) → **fixed** (`aacda50f`, `duration_refs::tracks_phased_out`, 4
    tests).
  - The rulings read (both rounds) → **none**.
- casting.rs (fresh sample):
  - The seven killed: `2099:33` (Etherium Sculptor, Stonecoil Serpent), `2206:55` (Spoils of War, CR 107.3c),
    `2330:13` (Opposition Agent, CR 609.4b), `3342:17` (Grand Architect, Prismite, CR 106.6), `3868:17` (Yasharn),
    `3944:33` (Sigarda, Mogis), `4179:41` (Draconic Roar) → **fixed** (missing tests). The review's "The Opposition
    Agent test's reading (mana spent as though any color pays "Spend only black mana on X") is 609.4's ..., not a
    judgment call" → **none** (CR 609.4: "For purposes of that effect, treat the game exactly as if the stated
    condition were true."; Opposition Agent's ten rulings and Consume Spirit's two say nothing against it).
  - Equivalent: `207:37` and `5029:53` (`ask_option`'s index), `574:37` (the dead function, Part 1), `1835:20` (a
    keyword the inset gains, reason broadened by the review: plotted cards), `2243:13` (Enchant without the Aura
    subtype: none in scope), `2379:17` (`DefinedX` in no additional cost), `3671:58` (`SpendAsAnyColor` for
    `ThisSpell`, never built), `4608:51` (a sacrifice that didn't happen), `4801:54` (zero-count counter kinds),
    `5155:21` and `5212:21` (dead arms after `expand_repeated` and `fold`), `5294:26` (the practical bound, as before
    R3), `5505:9` (no `Not` over X) → **none** (equivalent: each by the code path, the probes and the review's dump
    of the 32,769 cards in scope).
  - `2166:25` (the Shoals' X, triaged equivalent; overturned by the review: equivalent only through R1, killed by a
    review test since) and `5264:41` (observable under Bolas's Citadel before R3) → **fixed** (with R1 and R3).
  - "Not fixed: `can_play_land_now` is dead code to delete. An activated ability's offered X isn't narrowed ..." →
    Part 1, item 1.
  - Review, R1 (CR 202.3e, 601.2e, 601.2f: the greatest X judged with X as 0 in its mana value and without the
    601.2e prohibitions: Reidane, Krosan Drover, Void Winnower) → **fixed** (`87107bb5`); its extension of
    `default-numbers` → Part 1, item 4.
  - Review, R2 (CR 601.2h, 701.67a: the same mana counted for a spell's mana cost and its waterbend cost) → **fixed**.
  - Review, R3 (CR 701.67a, 701.68a: the practical bound below what waterbend can pay and below Soul Immolation's
    cap) → **fixed**; its remainder, "An uncapped part with no limit of its own still gets the practical bound (no
    such spell in the pool)" → Part 1, item 1.
  - Review, test errors (4) → **fixed** (by the review).
  - Review, "Checked, no change" (every ruling of the tests' cards) → **none**.
- combat.rs (fresh sample):
  - The two timeouts (`1426:5`, `1436:49`: the search budget removed, twenty goaded creatures under Crawlspace) →
    **none** (killed by timeout; the review corrected the board).
  - The eleven killed: `270:13`, `2475:5`, `2738:38`, `3104:21`, `3113:45`, `3196:27`, `3583:36`, `3915:66`,
    `3994:21`, `4366:21`, `4698:29` → **fixed** (missing tests and an assertion). Within them: `2738:38`'s Aeon
    Engine ruling ("anything that cares about this order ... will use the new order") left uncited because CR 805.2
    finds the primary player by seat → **none** (805.2: "Within each team, the player seated in the rightmost seat
    from that team’s perspective is the primary player."); `4366:21`'s "that player" of "attacks a player alone",
    which neither card in scope reads (a custom card with compiled text) → **none** (no card; the test pins the
    compiled referent).
  - `1536:34` and `2386:32`, triaged equivalent, not equivalent once the declarations counted pass 100,000 → **fixed**
    (two review tests on alike Mogg Flunkies).
  - `3003:57` and `3159:36` (every recorded blocker live and on the battlefield) → **none** (equivalent; the
    invariant they rest on held in the probe and is restored for departed players by R2).
  - Review, R1 (CR 508.1d, 509.1c: the search's bound counted requirements on an attacker or on a whole declaration
    that no creature still to choose could obey, so on eighteen-creature boards the budget accepted illegal
    declarations: Irresistible Prey, Trove of Temptation) → **fixed** (`0b23673b`); the decided
    `requirement-search-budget` updated → Part 1, item 3.
  - Review, R2 (CR 506.4, 800.4a, 510.4, 800.4j: a player leaving the game left the objects they own in combat) →
    **fixed** (`0b23673b`, `243c7e87`).
  - Review, "No test error"; the rulings read → **none**.

### docs/agents/engine-gaps.md

- The marks on triggers-fixes-2's "Left" ("Phasing in the same event as a look-back check isn't undone": fixed by
  register-sweep-5's review), on its review's "Left" (Kraven's appearance and the later batch: fixed by
  triggers-fixes-3) and on Stolen Uniform (fixed by register-sweep-5) → as the sections they point to (counted
  there and in register-sweep-5's report).
- "Handed over by register-sweep-5" → **none** (that item's own section: its two fixes counted in its report, its
  two reachable gaps fixed by triggers-fixes-3 below; its seven latent gaps (triggers-fixes-2's conservative limits,
  GI13's two forms, M3, L1, the payments with an alternative, the "each player" number, the phased-in prepared
  copy) still listed there, none touched in the window, so not counted again; its "Not gaps" (M5, GI22's
  recomputation point) as register-sweep-5 found).
- "Done by triggers-fixes-3":
  - 1., Vigorous Charge's intervening "if" checked as its delayed batch ability triggers (CR 603.4) → **fixed**
    (`5991957f`); "Its events that look back are matched against the game before them too (... latent: no delayed
    batch ability in the pool looks back)" → **fixed** (a latent fix with it); "a delayed ability that triggers only
    once is used up only by a group that meets it" → Part 1, item 2 (the first-group choice fixed, the waiting
    registered); ""one or more opponents each" keeps the first such group, as for printed abilities" → **none**
    (`BatchPer::AnyPlayer` triggers once per batch, as `check_batch_triggers` does for printed abilities; no
    delayed ability in the pool has that grouping: the 15 group per player, object, other object or batch).
  - 2., Kraven the Hunter's look-back comparison (CR 603.10) → **fixed**; the review's added forms (a player
    controlling a number of permanents, devotion, domain, a value picked among objects) and `Sel::TriggerLki` →
    **fixed** (the review); the cost measured ("no measurable change", at most about 5%) → **none** (a measurement).
  - 3., the "later batch" limit, and the review's kept last known status (a creature attacking as it left, CR 506.4,
    608.2h) → **fixed** (`5991957f`, `393e2793`).
  - "Left" → Part 1, item 2.

### docs/agents/yield.tsv (5 rows)

Every row's note was read; each row's item is above, and no passage is only in a row: the layers.rs row's "latent,
not fixed: one object's ties go by ability uid" (counted above), register-sweep-5's (its own summary),
triggers-fixes-3's, the casting.rs row's "Not fixed: dead can_play_land_now; an activated ability offers X beyond
what its non-mana parts can pay" and "an uncapped part with no limit of its own keeps the practical bound" (Part 1,
item 1), and the combat.rs row's "requirement-search-budget (decided deviation) updated, its revisit (an exact
method) flagged for the user" (Part 1, item 3) → as their sections (no tag of their own).

### The range.rs sample

Not landed when this item finished: `origin/claude/mtg-rules-engine-lkr27h` was still at this item's base
(`dbd6066d`) when fetched at the start, before the report was written (Dec 10, 07:05 UTC) and again before returning
(07:22 UTC; `git merge --no-edit origin/claude/mtg-rules-engine-lkr27h`: "Already up to date."), and again by the
review (08:22 and 08:49 UTC, and as `scripts/land.sh` merged before landing), so there was nothing to merge, and its
passages (docs/MUTATION.md's "multiplayer/range.rs (fresh sample)", its mutation-2 bullet and yield row) are left to
the next sweep.

## Summary

**Counts** (one outcome per tag in Parts 1 and 2; a tag may cover several behaviors of one passage, as "`207:37` ...
`5505:9` → none" does, and a fix named in two passages is counted at each): 1 registered, 0 cited, 22 fixed (4
here: `can_play_land_now`, the ability's offered X, the once-only batch choice with the range fix found beside it,
and the review's: the ability's X bound, "Pay X {E}" bounded by the player's energy; 18 by the items themselves), 4
gaps (all latent and confirmed listed: the uncapped part's practical bound, triggers-fixes-3's two appearance limits
as one, the `reads_other_permanents` blind spots, the `key_order` ties), 25 none; 52 outcomes (the implementer's 51
and the review's one). By source: Part 1 11 (1 registered, 4 fixed, 3 gaps, 3 none); docs/agents/items 3 (3 none);
docs/agents/reports 3 (1 fixed, 2 none);
docs/MUTATION.md 27 (12 fixed, 1 gaps, 14 none); docs/agents/engine-gaps.md 8 (5 fixed, 3 none);
docs/agents/yield.tsv 0 (every row's passages are in their sections). The register has 281 entries (59
provisional), one more than at this item's base.

**New register entries**: `once-only-delayed-trigger-waits-past-a-false-intervening-if` (provisional): a delayed
triggered ability without a stated duration whose intervening "if" is false when its trigger event occurs keeps
waiting and triggers at a later occurrence that meets it (the engine's behavior), rather than being used up by the
next occurrence (CR 603.7b with 603.4); no card in the pool can show it. Every other behavior a reasonable judge
could read differently was registered by the item that wrote the passage, or isn't reached by any card.

**Changed entries** (no Status changed):

- `default-numbers` (decided): its Decision says the casting.rs review's corrections are plain consequences of CR
  202.3e, 601.2e and 701.67a and of the spell's own cap; that an activated ability whose cost uses X in a part other
  than mana is offered X up to the greatest at which the cost could be paid (this item's fix, a plain consequence of
  601.2h with 602.2b), its default unchanged; and that the practical bound of an uncapped part is an engine limit no
  card reaches (listed). Its Rules field quotes 602.2b, 601.2h and 733.1; its Code and Tests lines name the fix and
  its test. The review added that the values considered reach what each such part could be paid with ("Pay X {E}":
  the player's energy), with its Code (`activation_costs::x_bound`) and test.
- `requirement-search-budget` (decided by the user, a deviation): its Decision says the combat.rs review's bound is a
  plain bug fix within the decision; its Affects line names the requirements no greedy start places a creature for
  ("must be blocked if able" and its variants, 45 cards, 40 of them in docs/verified-cards.tsv; Trove of Temptation's).
- `lookback-intervening-if-sees-the-board-before` (provisional): its Rules field quotes Twincast's other five rulings
  (2021-03-19), and (the review) its Decision names the new entry where it states that a once-only delayed batch
  ability is used up only by a group that meets its "if". Its reading and engine limits are unchanged.
- `once-only-delayed-trigger-waits-past-a-false-intervening-if` (new, above): the review added to its Why the
  printed counterpart of the alternative ("Whenever [event] for the first time each turn, if [condition], ..."
  doesn't trigger at a later occurrence that turn when its condition was false at the first), and the register's
  other "the next time" entries, which lean the alternative's way: `next-adapt-effects-all-used-by-that-adapt`
  (decided, following the user's `next-roll-extra-die-same-roll`, Nov 4) has the next adapt use up "the next time
  [it] adapts" effects even where they change nothing.

**Fixed here** (`fb0f8824`, `cf60ccfd`; the review's `e8f58a53`): the dead `can_play_land_now` deleted; an
activated ability's offered X narrowed to the greatest its cost could be paid at (Martyr of Spores offered 1, not 6,
with one green card in hand; CR 601.2h, 602.2b); a once-only delayed batch ability's controller chooses which
simultaneous group causes it to trigger (CR 603.7b), and a group not entirely within the controller's range of
influence no longer uses it up (CR 801.7; both latent: no card); and the review's: an activated ability's X bounded
also by what each cost part pays with, so "Pay X {E}" reaches the player's energy (Chthonian Nightmare, ten energy
and three objects, could be activated for an 8-mana-value creature card only since; CR 107.3a, 602.2b). No card's
tier changes (the every-card sweep of the 123 cards whose activated abilities use X outside mana, after the review's
fix, below): the first is dead code, the third and fourth reach no card, the second changes only the range a ChooseX
decision offers, and the review's lets five cards offer, and Chthonian Nightmare and HELIOS One activate for, values
of X they couldn't before.

**Judgment calls this item made**: fixing the ability's offered X as a plain consequence of 601.2h with 602.2b (an X
whose cost can't be paid leads only to the activation being reversed, 733.1) rather than registering it, and calling
it small; calling the once-only group choice a plain bug (603.7b's second sentence) and fixing it although no card reaches it; registering
the waiting of a once-only delayed ability past a false intervening "if" as a reading (provisional), not a plain bug,
because 603.7b's "the next time its trigger event occurs" and its "will trigger only once" point different ways for
it; calling triggers-fixes-3's two appearance limits latent from the code (a snapshot before each move of several
objects, the union of snapshots' abilities) rather than from a probe; calling the `key_order` ties a determinism gap
rather than a reading (the CR orders same-timestamp effects no further, and every tie in the pool commutes); calling
`requirement-search-budget`'s and `default-numbers`' Dec 5 changes plain consequences of the CR (so decided, needing
no decision of the user); and the scope boundary (`51ecd499`). The review's: the X bound a plain bug, small, fixed
(the policy's "the greatest at which its cost could be paid" isn't met by a bound below it); the appearance limits
latent, confirmed by a probe (see Review); the new entry a genuine reading, kept provisional.

**Tests added**: `tests/cr/r602_002b_activated_ability_x_offered.rs` (2: Martyr of Spores offered X up to the green
cards it could reveal, one and two; the review's Chthonian Nightmare offered X up to its ten energy, X = 8 returning
Ulamog's Crusher); `tests/cr/r603_007b_once_only_delayed_batch.rs` (3: the controller's choice of
group for a once-only batch ability, and the two pinning `once-only-delayed-trigger-waits-past-a-false-intervening-if`,
event by event and for a batch); `tests/cr/r801_delayed_trigger_range.rs` (2: a once-only batch ability not used up
by an event partly outside the range, the regression test, and by a creature dying outside it). Each hand-built
ability is built from the engine's AST (no card has one).

**Handed over**: nothing to a running item. engine-gaps.md's new section "Handed over by register-sweep-6" names the
four fixes (the review's fourth) and the registration, lists the four latent gaps confirmed (the uncapped part's practical bound;
triggers-fixes-3's appearance limits; the `reads_other_permanents` blind spots; the `key_order` ties) and what was
checked and isn't a gap (`requirement-search-budget`'s bound, `default-numbers`' corrections). docs/MUTATION.md marks
the casting.rs sample's "Not fixed" and the layers.rs review's latent as done or listed.

**Remaining**: the provisional entries (59) and the deviations await the user, among them `requirement-search-budget`'s
revisit (an exact method, docs/agents/finish-line-plan.md §5); the gaps listed in "Handed over by register-sweep-5"
and "Handed over by register-sweep-6" await an item (no card in scope reaches any of them).


## Checks (the implementer's)

Dec 10, in this worktree (branch wip/register-sweep-6, based on `dbd6066d`):

- The fixes' tests fail with the fixes reverted (one build with `casting.rs` and `delayed_batches.rs` as at the base:
  Martyr of Spores offered X up to 6, not 1; the once-only batch ability asking nothing; one more build with the
  range fix alone reverted: the ability used up by the event partly outside the range) and pass with them; the two
  tests pinning `once-only-delayed-trigger-waits-past-a-false-intervening-if` pass (they pin the engine's behavior,
  which this item doesn't change), and so does the range test that passes either way (it says so).
- Quotations, by `scripts/check_brief_quotes.py quotes` on two extracts: the CR rules, rulings and Oracle texts this
  item put into the register (25: 603.7b, 603.4, 603.7, 602.2b, 601.2h, 733.1, 701.68a, 613.7, 613.7a, 603.10,
  107.3a; the rulings of Xira, the Golden Sting, Dynaheir, Invoker Adept and Jaya's Phoenix; the Oracle texts the new
  entry and `requirement-search-budget`'s Affects line quote) and this report's other quotations (29: 611.2b, 707.9b,
  205.3d, 609.4, 805.2, 202.3e, 701.67a, 508.1d; the rulings of Glasspool Mimic, Martyr of Spores, Twincast, Reidane
  and Void Winnower; nine passages of the docs): 0 problems. `rules-fields`: every ruling of the cards the new entry
  names is quoted (6 of 3 cards), and every ruling of the cards `lookback-intervening-if-sees-the-board-before`
  names but the names inside Oubliette's rulings and the land type Desert.
- `mtg-tools interpretations --check`: 281 entries (59 provisional), 0 problems; docs/INTERPRETATIONS.md and
  docs/DECISIONS.md regenerated ("281 register entries: 123 decided by the user, 10 by the sources, 89 by the
  coordinator or a worker (0 of them naming no decider), 59 provisional, 0 needing a source line").
  `rulings-coverage --check`: texts=33955 cited=31884 exempt=200 open=7 (unchanged: the new tests cite no ruling).
- The every-card sweep (`--names`) of the 123 cards whose activated abilities use X in a cost part other than mana,
  after the fix (`target/every-card-rs6.tsv`): 246 games, 0 failures, every card cast or played; the tier file is
  unchanged (a card's sweep outcome is whether it was cast and its failures, both as carried over).
- `cargo fmt --all -- --check`: clean; `cargo build --workspace --all-targets`: no warnings (the scratch probe
  removed).
- `cargo test --workspace` on the final code: 34,615 tests passed, 0 failed (6 ignored, as before; mtg-engine: cards
  6,906, cr 3,385 with the six new ones, rulings 22,067, keywords 1,685, actions 261, properties 26; mtg-api,
  mtg-data with the register's and the discrepancy log's checks, mtg-sim, mtg-tools), in 7 minutes. The partial
  sweep ran before the range fix, which reaches no card (no delayed batch ability in the pool triggers only once).

## Review

Dec 10, by the reviewer of register-sweep-6, on the implementer's commits (`fb0f8824` to `c4ee6756`); every outcome
checked, not a sample.

**Found and changed:**

1. **An engine bug beside the offered-X fix: an activated ability's X bound** (Part 1, item 1, the review's bullet;
   `e8f58a53`). The implementer's narrowing searches down from `activation_costs::x_bound`, which took the mana, the
   objects and the counters on permanents only, so "Pay X {E}" stopped below the player's energy (the spell path's
   `x_bound_of_parts` also counted a player's counters as counters on permanents): Chthonian Nightmare couldn't be
   activated for a target whose mana value was above the objects counted. A plain bug (CR 107.3a, 602.2b; its
   rulings say energy counters are the player's and can be paid up to what the player has), reached by verified
   cards, small: fixed, with a regression test that fails with the fix alone reverted (one build: the activation is
   refused). `default-numbers` (decided) says so, with its Code and Tests lines; engine-gaps.md lists it as 4. of
   "Fixed by register-sweep-6". Counted as one engine bug and one outcome (Part 1: 11, 52 in all).
2. **A test error**: `a_once_only_delayed_batch_ability_whose_if_is_false_keeps_waiting` cited 603.2c ("it can
   trigger repeatedly if one event contains multiple occurrences"), which it doesn't exercise (one damage event per
   Shock, grouped per batch): dropped. The choice test keeps it (one combat damage event with two creatures'
   occurrences, two options).
3. **The new provisional entry's Why** gave the alternative only 603.7b's wording. Added: the printed counterpart (a
   "for the first time each turn, if ..." ability doesn't trigger at a later occurrence when its condition was false
   at the first), and the register's other "the next time" entries, which lean the alternative's way
   (`next-adapt-effects-all-used-by-that-adapt`, decided, following the user's `next-roll-extra-die-same-roll`: the
   next adapt uses up "the next time [it] adapts" effects even where they change nothing), with the difference that
   a delayed ability whose condition is false doesn't trigger at all (603.4). `lookback-intervening-if-sees-the-board-before`'s
   Decision, which states the same waiting for batches, now names the new entry. Both given in full below, as they
   stand. No Status changed.
4. **Report corrections**: the probe compiled the 32,111 cards of docs/verified-cards.tsv, 35 of them unsupported
   (not "that aren't unsupported"); `requirement-search-budget`'s Affects line and Part 1, item 3: 45 cards say "must
   be blocked", 40 of them in docs/verified-cards.tsv (four of the 45 are legal nowhere, one more isn't in the
   file); the Summary's counts, Changed entries, Fixed here, Judgment calls, Tests added and Handed over follow the
   changes above.

**Checked, no change:**

- Scope: `51ecd499` is register-sweep-5's items commit (2026-12-04 16:26:57 UTC); `git log --since` on the branch
  history at `dbd6066d` gives exactly the 34 commits of `51ecd499..dbd6066d` plus `51ecd499` itself, so no commit
  dated in the window is outside the range and none in the range predates it (the layers.rs commits based on
  `25eea602` are in both). The five sources' window diff is 1,031 added lines besides the two sweep documents
  (MUTATION.md 733, engine-gaps.md 151, mutation-2 110, triggers-fixes-3 32, yield.tsv 5), read whole by the review
  too; every line with one of the brief's words maps to an outcome above (the items' briefs and the "Next" line are
  plans; register-sweep-5's report's own outcomes and Review, whose two findings engine-gaps.md carries, as
  register-sweep-5 treated register-sweep-4's). No passage missed.
- Every outcome, the 25 none included: each reason holds. Among them: Opposition Agent's any-color mana paying a
  black-only X is 609.4b ("this affects only how the player may pay a cost"; no ruling of Opposition Agent, Consume
  Spirit or any "as though it were mana of any color" card says otherwise); the primary player by seat after Aeon
  Engine reverses the turn order is 805.2's "rightmost seat"; `913:13` is 611.2b's "never starts"; `1840:5`'s ties
  are 613.7's silence (no non-commuting tie in the pool, the determinism gap listed); the copy exception staying
  without creature types is 707.9b and 205.3d with Glasspool Mimic's ruling; `requirement-search-budget` is decided
  by the user (Nov 18, as docs/DECISIONS.md and docs/agents/finish-line-plan.md §5 record; its Status has been
  "decided" since the register file's first commit in this history), and the combat.rs review's bound is a bug fix
  inside it, its revisit flagged for the user; `default-numbers`' Dec 5 additions are plain consequences of 202.3e,
  601.2e, 701.67a and the spell's own cap, and this item's (and the review's) of 601.2h with 602.2b;
  `put-onto-the-battlefield-flipped-any-card` was made "decided by the rules" by register-sweep-5, whose review
  agreed. No passage involves the standing policies ("an opponent chooses", battles, pre-Dominaria "a player"
  rulings, a ruling against the Oracle text).
- The register comparison, redone by script: 7 entries changed in the window (the same three decided and four
  provisional), none added or removed; at this item's head one added and three changed. The three provisional
  entries register-sweep-5 gave in full are word for word as it gave them.
- The review's own compile of the 32,111 cards (a scratch test, not committed): 15 delayed batch abilities, every
  one with a stated duration ("this turn", "until your next turn") and none once-only, grouped per player, object,
  other object or batch (none `AnyPlayer`), Vigorous Charge's the only one with an intervening "if"; 375 once-only
  delayed abilities on 366 cards, 74 cards with a condition (9 with an intervening "if": Elkin Lair, Glimpse the
  Impossible, Grinning Totem, Mnemonic Betrayal, Planeswalker's Mischief, Psychic Theft, Shirei, Shizo's Caretaker
  and Storybook Ride at the beginning of a step, Xira, the Golden Sting on a death); the 123 cards whose activated
  abilities use X outside mana, the implementer's list exactly; and 2,754 trigger conditions that may look back
  (2,676 printed, 220 of them derived from keywords such as undying, which the implementer's 2,533 left out, and 78
  delayed). Every form those conditions use (311 distinct variants and values) was read: besides the four the lists
  flag (Kraven the Hunter, Syr Vondam, Sunstar Exemplar, Fight for the Throne, Stolen Uniform), they read the event's
  object, the source (its zone, attachment, chosen type, the creature blocking it), damage history, or players.
  The `reads_other_permanents` blind spots are latent.
- The appearance limits (triggers-fixes-3's "Left"), classed latent by reading the code: confirmed by a probe. A
  scratch instrumentation of `flush_events_now` logged every batch whose zone changes carry two or more look-back
  snapshots, flagging those where a snapshot kept the appearance or a later one had an ability needing it that the
  first didn't. The engine suite (cards, cr, rulings, keywords, actions: 34,305 tests) logged none; 300 two-player
  random-deck games logged 18 such batches (costs paid in parts and multi-move resolutions: Sandstone Deadfall,
  Paleontologist's Pick-Axe), none flagged; 100 four-player games logged 25, one flagged: two snapshots, both with
  the appearance and the same abilities needing it (a batch moving two players' permanents), so no ability started
  to function within the batch. A difference needs one that does, which the batch sites (`happens_together` and the "each player"
  instructions performed in turn) can produce only with a look-back ability whose permanent enters, or whose card
  arrives in a graveyard, between two moves of one instruction; no card known.
- The fixes: one build with `casting.rs`, `delayed_batches.rs` and `activation_costs.rs` as at the base: Martyr of
  Spores offered `Some(6)`, the once-only batch ability asking nothing, the range test's ability used up, and
  Chthonian Nightmare's activation refused, all four failing; the two waiting tests and the event-by-event range
  test pass either way, as stated. The narrowing is general (any part `cost_part_has_x` names; the alternative cost
  announced; the ability's condition on X), optimistic as the spell path's, and leaves the default (the least
  payable) as it was; the batch choice follows `fire_once_delayed` (the delayed ability's controller, CR 603.7b), and
  the range check before it is `fire_once_delayed`'s (CR 801.7). The tests' citations hold (but 2. above), and
  every ruling of the cards the new tests set up was read (Martyr of Spores 3, Chthonian Nightmare 11, Ulamog's
  Crusher 3; the others have none).
- The new entry is a genuine reading: CR 603.7b and 603.4 quoted verbatim; every ruling of Xira, Dynaheir and Jaya's
  Phoenix quoted with its date (`rules-fields`: 6 of 3 cards); the rulings of the eight "at the beginning of the next
  [step], if ..." cards (Elkin Lair 2, Glimpse the Impossible 2, Grinning Totem 3, Mnemonic Betrayal 5,
  Planeswalker's Mischief 3, Psychic Theft 4, Shirei 4, Storybook Ride 1) and a search of every ruling about delayed
  triggered abilities and "the next time" say nothing either way. Twincast's seven rulings, `default-numbers`' new
  CR quotes (602.2b, 601.2h, 733.1) and `requirement-search-budget`'s quotations (Trove of Temptation's Oracle text,
  the "must be blocked" variants of Ace's Baseball Bat, Slayer's Cleaver and Gorm the Great) are verbatim, and the
  rulings of the cards its Affects line now names (Ace's Baseball Bat 4, Gaea's Protector 3, Gorm the Great 11,
  Joraga Invocation 2, Predatory Impetus 7, Slayer's Cleaver 4) agree with the maximum the search looks for (Joraga
  Invocation's 2015-06-22: "If multiple attacking creatures must be blocked if able, the defending player must
  assign at least one blocker to each of them if possible."); this report's quotations were checked by script
  against the CR, the rulings, the Oracle texts and the docs.
- After the review's changes: `cargo build --workspace --all-targets` with no warnings; `cargo fmt` clean;
  `mtg-tools interpretations --check`: 281 entries (59 provisional), 0 problems (docs/INTERPRETATIONS.md
  regenerated); `rulings-coverage --check`: texts=33955 cited=31884 exempt=200 open=7 (unchanged: the new test's two
  Chthonian Nightmare rulings were cited already); the every-card sweep (`--names`) of the 123 cards again, after the
  review's fix: 246 games, 0 failures, every card cast, the same nine abilities unused (no tier change); `cargo test
  --workspace`: 34,616 passed, 0 failed, 6 ignored.

## The new or changed provisional entries, in full (copied from the register)

For the user: the provisional entry this item added, and the one changed in the window that no report has given in
full since (`lookback-intervening-if-sees-the-board-before`, changed by triggers-fixes-3 and its review after
register-sweep-5's report, and here in its Rules field and, by the review, a reference to the new entry). Each quotes its CR rules verbatim and every ruling of
the cards it names, with dates (from data/: CR effective 2026-09-25, Scryfall rulings), and gives the alternatives.
The other provisional entries changed in the window (`if-you-dont-pay-as-unless-in-loops`,
`range-damage-received-events`, `range-combat-conditions-combined`) are in full in register-sweep-5's report, word
for word as they stand. No Status changed here.

(`docs/interpretations/triggers-durations.md`; new here; its Why extended by the review: the printed "for the first time each turn" counterpart and the register's other "the next time" entries)

### once-only-delayed-trigger-waits-past-a-false-intervening-if: A delayed triggered ability without a stated duration whose intervening "if" is false when its trigger event occurs keeps waiting for a later occurrence
- Kind: interpretation
- Status: provisional
- Rules: 603.7b "A delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a stated duration, such as “this turn.” If its trigger event occurs more than once simultaneously and the ability doesn’t have a stated duration, the controller of the delayed triggered ability chooses which event causes the ability to trigger." / 603.4 "A triggered ability may read “When/Whenever/At [trigger event], if [condition], [effect].” When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers, it checks the stated condition again as it resolves. If the condition isn’t true at that time, the ability is removed from the stack and does nothing. ..." / 603.7 "An effect may create a delayed triggered ability that can do something at a later time. ..." / Xira, the Golden Sting's ruling (2022-09-09), its only one, not about this: "The delayed triggered ability created as Xira's ability resolves will trigger even if Xira is no longer on the battlefield when that creature dies." / Dynaheir, Invoker Adept's rulings (2022-06-10), both: "Dynaheir has received an update to its Oracle text. Specifically, the delayed triggered ability doesn't trigger if you activate a mana ability that costs four or more mana to activate." (an event its condition doesn't describe, which isn't its trigger event) and, not about this, "Dynaheir, Invoker Adept doesn't actually grant haste to creatures you control, nor does it let you attack with them as though they had haste." / Jaya's Phoenix's rulings (2023-07-28), all three, not about this: "Copying a loyalty ability doesn't add or remove loyalty counters from any object." and "The copy of the loyalty ability resolves before the loyalty ability it's copying. It resolves even if that loyalty ability is countered." and "If the loyalty ability has -X in its cost, the copy uses the same value of X."
- Question: A delayed triggered ability without a stated duration has an intervening "if" ("When [event], if [condition], [effect]", CR 603.4), and its trigger event occurs while the condition is false, so it doesn't trigger. Is it then used up, the next time its trigger event occurs having passed (603.7b: it "will trigger only once—the next time its trigger event occurs"), or does it keep waiting and trigger at a later occurrence of the event that meets the condition?
- Decision: Provisional (work item register-sweep-6, Dec 10, registering the engine's behavior, which the review of item triggers-fixes-3 stated for delayed abilities about a batch of events, Dec 4). It keeps waiting: an occurrence of its event that fails its intervening "if" doesn't use it up, and it triggers (once) at the first occurrence that meets it, matched event by event and for a "one or more" batch alike (a batch's groups that fail the "if" don't use it up either). "At the beginning of the next [step]" is the exception that isn't one: it can occur only once, so when that step begins with the "if" false, it never triggers (the engine removes it). A condition that is part of the event rather than an intervening "if" ("When you next activate an ability that isn't a mana ability this turn by spending four or more mana to activate it", Dynaheir, Invoker Adept; "copy the next loyalty ability you activate this turn when you activate it", Jaya's Phoenix) describes which events are its trigger event, so an event without it isn't one: those keep waiting under either reading.
- Alternatives: It's used up at the next occurrence of its trigger event whether or not the condition is true then (603.7b read with 603.4's distinction between the trigger event and the condition: "the next time its trigger event occurs" is the one time it can trigger, and with the condition false it "does nothing"), as the engine already does for "at the beginning of the next [step], if ...".
- Why: 603.4 separates the trigger event from the condition, and 603.7b ties the one trigger to "the next time its trigger event occurs", which supports the alternative (as a printed "Whenever [event] for the first time each turn, if [condition], ..." doesn't trigger at a later occurrence that turn when its condition was false at the first: the first occurrence was its trigger event); but 603.7b's point is that a delayed ability triggers only once ("unless it has a stated duration"), and one that didn't trigger hasn't used its once. The register's other "the next time" effects lean the alternative's way (added by the review of work item register-sweep-6): `next-adapt-effects-all-used-by-that-adapt` (decided, following the user's `next-roll-extra-die-same-roll`, Nov 4) has a creature's next adapt use up "the next time [it] adapts" effects even where they change nothing ("Skipping an adapt without counters would keep the effect for an adapt it could matter to, against "the next time"."), though those effects apply to the event, where a delayed triggered ability whose condition is false doesn't trigger at all (603.4). No ruling addresses it, and no card in the pool can show it: of the delayed triggered abilities without a stated duration that have an intervening "if", all but one (eight cards) are "at the beginning of the next [step], if ...", and the one, Xira, the Golden Sting's ("When that creature dies, if it has an egg counter on it, ..."), has an event, that creature dying, that occurs at most once; the 15 delayed abilities about a batch all have a stated duration (a compile of the 32,111 cards of docs/verified-cards.tsv, Dec 10). Hence provisional, for a future card.
- Affects: no card in the pool (Xira, the Golden Sting can't show it, its creature dying once); delayed abilities without a stated duration with an intervening "if" on an event that can occur again.
- Code: `crates/mtg-engine/src/triggers.rs` (the delayed triggers in `detect_triggers`: `spent` only for "at the beginning of"); `crates/mtg-engine/src/delayed_batches.rs` (`triggered_by_batch`: an ability that triggers only once is removed only when a group meets its "if").
- Tests: `tests/cr/r603_007b_once_only_delayed_batch.rs` (`a_once_only_delayed_ability_whose_if_is_false_keeps_waiting`, `a_once_only_delayed_batch_ability_whose_if_is_false_keeps_waiting`).

(`docs/interpretations/triggers-durations.md`; changed in the window by triggers-fixes-3 and its review (its Decision's engine limits, Affects, Code, Tests and Rules), after register-sweep-5 gave it in full; changed here: its Rules field (Twincast's five other rulings) and, by the review, its Decision's reference to the new entry)

### lookback-intervening-if-sees-the-board-before: The intervening "if" of an ability that looks back in time is checked, as it triggers, against the permanents immediately before the event
- Kind: interpretation
- Status: provisional
- Rules: 603.4 "A triggered ability may read “When/Whenever/At [trigger event], if [condition], [effect].” When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers, it checks the stated condition again as it resolves. ..." / 603.10 "Normally, objects that exist immediately after an event are checked to see if the event matched any trigger conditions, and continuous effects that exist at that time are used to determine what the trigger conditions are and what the objects involved in the event look like. However, some triggered abilities are exceptions to this rule; the game “looks back in time” to determine if those abilities trigger, using the existence of those abilities and the appearance of objects immediately prior to the event. ..." / 603.10a "Some zone-change triggers look back in time. These are leaves-the-battlefield abilities, abilities that trigger when a player sacrifices a permanent, abilities that trigger when a card leaves a graveyard, and abilities that trigger when an object that all players can see is put into a hand or library." / Lifeline's rulings: 2004-10-04 "It works for all players and has errata to remove the “your graveyard” text."; 2004-10-04 "It fails to bring the creature back if the creature is not still in the graveyard at the end of turn."; 2004-10-04 "The creature comes back even if Lifeline leaves the battlefield after triggering, but before it resolves."; 2004-10-04 "If multiple creatures are coming back, they come back one at a time, not all at once. This is because Lifeline triggered once for each creature and set up a separate “at end of turn” effect for each."; 2010-03-01 "If more than one creature is on the battlefield and all the creatures on the battlefield go to the graveyard at once, then none of them are returned at end of turn. This is because Lifeline’s ability has an intervening-if clause, which means that there must be at least one creature on the battlefield at the time the ability resolves." / Attendant of Vraska's rulings (2018-10-05): "The amount of life gained is equal to Attendant of Vraska’s power as it last existed on the battlefield."; "If you don’t control a Vraska planeswalker as Attendant of Vraska’s triggered ability resolves, possibly because Vraska left the battlefield at the same time as Attendant of Vraska, you won’t gain life."; "If Attendant of Vraska’s power was negative, you don’t lose or gain life." / Wretched Camel's rulings (2017-07-14): "For abilities that trigger only if you control a Desert or there is a Desert card in your graveyard, one condition must be true as the ability triggers and one must be true as the ability resolves. They don’t have to be the same condition, though. For example, you could sacrifice your only Desert after the ability triggers but before it has resolved."; "If an ability checks whether you control a Desert or there is a Desert card in your graveyard, having more than one doesn’t matter. Controlling one is the same as controlling five. There is also no extra bonus for both controlling one and having one in your graveyard." / Bridge from Below rulings (2018-12-07): "If Bridge from Below isn't in your graveyard immediately before a creature dies, its abilities won't trigger at all. If Bridge from Below isn't still in your graveyard as its first ability resolves, you won't create a token."; not about this: "While Bridge from Below is on the battlefield, it has no effect. It does something only if it's in a graveyard. Yes, this is a bit weird.", "If a nontoken creature you control and a creature an opponent controls die at the same time, you choose the order in which Bridge from Below's triggered abilities resolve. You can create a token before you exile Bridge from Below." and "Neither ability cares who controlled the creature that died, only which graveyard it was put into. This means that if an opponent controls a creature you own, its death causes Bridge from Below's first ability to trigger, not its second." / Kodama of the Center Tree rulings (2005-02-01): "Soulshift is a leaves the battlefield trigger, so the gamestate is referenced immediately before the Soulshift trigger to determine the value of X. Soulshift X includes Kodama of the Center Tree. So, X is always at least 1."; "Kodama of the Center Tree can return itself to its owner’s hand if you control five or more Spirits when it is put into a graveyard from the battlefield." / Drizzt Do'Urden ruling (2021-07-23), on "Whenever a creature dies, if it had power greater than Drizzt's power, ...": "Drizzt's last ability checks his power both at the time the creature dies and at the time the ability resolves. Notably, this means that if several creatures with power greater than Drizzt's die at the same time, Drizzt's ability will trigger that many times, but some of those abilities may not put counters on him as they resolve." / Xira, the Golden Sting ruling (2022-09-09), not about this: "The delayed triggered ability created as Xira's ability resolves will trigger even if Xira is no longer on the battlefield when that creature dies." / Elesh Norn, Grand Cenobite ruling (2017-11-17), not about this: "If a second Elesh Norn, Grand Cenobite comes under your control, you'll put one into its owner's graveyard due to the “legend rule” at the same time that any of your opponents' creatures getting -4/-4 are put into their owner's graveyard for having 0 or less toughness." / Wrath of God, Lightning Bolt, Planar Cleansing, Vraska, Golgari Queen, Murder, Grizzly Bears, Hill Giant, Gray Ogre and Llanowar Elves (the other cards of the tests) have no rulings on this; Fight for the Throne has none. / (Added by work item register-sweep-5, Dec 4, which found them missing here; not about this, they are about Vraska's own abilities:) Vraska, Golgari Queen's rulings (2018-10-05) "You choose whether to sacrifice a permanent (and which one to sacrifice) while Vraska's first ability is resolving. No player may take actions between the time you choose which permanent to sacrifice and the time you do so." and "If a permanent has {X} in its mana cost, X is considered to be 0." and "Tokens that aren't a copy of something else don't have a mana cost. Anything without a mana cost normally has a mana value of 0." / (Added by the review of work item register-sweep-5, Dec 4, for the phasing the look-back undoes:) 610.4 "Some one-shot effects cause a permanent to phase out “until” a specified event occurs. A second one-shot effect is created immediately after the specified event. This second one-shot effect causes the permanent to phase in." / 702.26b "If a permanent phases out, its status changes to “phased out.” Except for rules and effects that specifically mention phased-out permanents, a phased-out permanent is treated as though it does not exist. It can’t affect or be affected by anything else in the game. A permanent that phases out is removed from combat. (See rule 506.4.)" / 702.26g "When a permanent phases out, any Auras, Equipment, or Fortifications attached to that permanent phase out at the same time. This alternate way of phasing out is known as phasing out “indirectly.” An Aura, Equipment, or Fortification that phased out indirectly won’t phase in by itself, but instead phases in along with the permanent it’s attached to." / Oubliette's rulings (2020-08-07), all nine: "If Oubliette leaves the battlefield before its triggered ability resolves, the target creature won't be phased out or tapped." and "Abilities that trigger when a creature becomes tapped won't trigger when the creature phases in tapped." and "Choices made for permanents as they entered the battlefield are remembered when they phase in." and "Any one-shot effects that are waiting “until [this] leaves the battlefield,” such as that of Kitesail Freebooter, won't happen when a permanent phases out." and "While a permanent is phased out, it's treated as though it doesn't exist. It can't be the target of spells or abilities, its static abilities have no effect on the game, its triggered abilities can't trigger, it can't attack or block, and so on." and "A creature phased out by Oubliette doesn't phase in during its controller's untap step as normal. Rather, it phases in immediately after Oubliette leaves the battlefield." and "Phasing out doesn't cause any “leaves the battlefield” abilities to trigger. Similarly, phasing in won't cause any “enters the battlefield” abilities to trigger." and "Each Aura and Equipment attached to a permanent that's phasing out also phases out. They will phase in with that permanent and still be attached to it. Similarly, permanents that phase out with counters phase in with those counters." and "Any continuous effects with a “for as long as” duration such as that of Awakener Druid ignore phased-out objects. Any such effects will expire if their conditions are no longer met after ignoring the phased-out objects." / Planar Cleansing, the other card of the test, has no rulings. / (Added by work item triggers-fixes-3, Dec 4:) Vigorous Charge's rulings (2024-11-08), all six: "If a spell's kicker cost was paid, the spell is "kicked."" and "If a card or token enters as a copy of a permanent, the new permanent isn't kicked, even if the original was." and "To determine a spell's total cost, start with the mana cost (or an alternative cost if another card's effect allows you to pay one instead), add any cost increases (such as kicker), then apply any cost reductions. The spell's mana value remains unchanged, no matter what the total cost to cast it was." and "If you copy a kicked spell on the stack, the copy is also kicked. If the copied spell is a permanent spell, the token the copy of that spell becomes when it enters is also kicked." and "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it." and "The kicker ability doesn't let you pay a kicker cost more than once." / Twincast's rulings (2021-03-19), the two its test relies on: "The copy will have the same targets as the spell it's copying unless you choose new ones. You may change any number of the targets, including all of them or none of them. ..." and "You can't choose to pay any alternative or additional costs for the copy. However, effects based on any alternative or additional costs that were paid for the original spell are copied as though those same costs were paid for the copy."; the others are not about this. (Added by work item register-sweep-6, Dec 10, which found them missing here:) Twincast's other five rulings (2021-03-19), not about this: "Twincast can copy any instant or sorcery spell, not just one with targets." and "If the spell has damage divided as it was cast, the division can't be changed, although the targets receiving that damage still can. The same is true of spells that distribute counters." and "If the spell that's copied is modal (that is, it says "Choose one —" or the like), the copy will have the same mode. A different mode can't be chosen." and "If the spell that's copied has an X whose value was determined as it was cast, the copy will have the same value of X." and "The copy is created on the stack, so it's not "cast." Abilities that trigger when a player casts a spell won't trigger. The copy will resolve before the original spell does."; the third, quoted in part above, in full: "The copy will have the same targets as the spell it's copying unless you choose new ones. You may change any number of the targets, including all of them or none of them. If, for one of the targets, you can't choose a new legal target, then it remains unchanged (even if the current target is illegal)." / 707.10 "... A copy of a spell or ability copies both the characteristics of the spell or ability and all decisions made for it, including modes, targets, the value of X, and additional or alternative costs. ..." / 702.33d "If a spell’s controller declares the intention to pay any of that spell’s kicker costs, that spell has been “kicked.” ..." / Austere Command's rulings (2020-11-10): "Each of the chosen modes happens sequentially. If a permanent has an ability that triggers whenever it or another permanent is destroyed, it will see permanents destroyed at the same time as it or before it, but not permanents destroyed by later modes."; not about this: "If the first and last modes are chosen, an artifact creature with mana value 4 or greater will have to be regenerated twice to survive. ..." and "If a card is exiled "until" another permanent leaves the battlefield, the exiled card returns to the battlefield immediately after that permanent leaves the battlefield during Austere Command's resolution, and it may be destroyed by a later mode." / 608.2c "The controller of the spell or ability follows its instructions in the order written. ..." / Syr Vondam, Sunstar Exemplar's rulings (2025-07-25), not about this (they are about its first ability): "Syr Vondam, Sunstar Exemplar’s first triggered ability refers to creatures you control being put into exile from the battlefield. It won’t trigger if a creature card is put into exile from another zone." and "If Syr Vondam, Sunstar Exemplar leaves the battlefield at the same time as one or more other creatures you control die or are put into exile, its first triggered ability will trigger for each of those other creatures." / Kraven the Hunter, Lord of Atlantis, Coral Merfolk, Headwater Sentries and Llanowar Elves have no rulings. / (Added by the review of work item triggers-fixes-3, Dec 4:) 506.4 "A permanent is removed from combat if it leaves the battlefield, if its controller or protector changes, if it phases out, if an effect specifically removes it from combat, if it’s a planeswalker that’s being attacked and stops being a planeswalker, if it’s a battle that’s being attacked and stops being a battle, or if it’s an attacking or blocking creature that regenerates (see rule 701.19), stops being a creature, or becomes a battle. A creature that’s removed from combat stops being an attacking, blocking, blocked, and/or unblocked creature. ..." / 608.2h "... If the effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it’s in the public zone it was expected to be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the object’s last known information. ..." / 603.7b "A delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a stated duration, such as “this turn.” ..."
- Question: Lifeline: "Whenever a creature dies, if another creature is on the battlefield, return the first card to the battlefield under its owner's control at the beginning of the next end step." Every creature dies at once. Does the ability trigger (the condition checked against the battlefield immediately before the event, as the look-back of 603.10 determines whether such abilities trigger) and then do nothing as it resolves, or not trigger at all (the condition checked immediately after the event)? The difference shows when a creature is put onto the battlefield while the abilities wait: then they return the creatures.
- Decision: Provisional (item triggers-fixes, Dec 4). For an ability that looks back in time (CR 603.10a), the trigger-time check of its intervening "if" sees the permanents as they were immediately before the event (those that left in the event as they last existed, without those that entered in it or later in the same flush of events), and the event's object as it was then (so the dying creature isn't "another creature"). Lifeline triggers for each creature when every creature dies at once and does nothing as it resolves unless a creature is on the battlefield then; the only creature dying alone doesn't trigger it. Conditions not about the battlefield (life totals, cards in hands, this turn's events) are read as before. Attendant of Vraska dying at the same time as the only Vraska planeswalker its controller controls triggers, and does nothing as it resolves unless a Vraska is on the battlefield under that player's control then (its ruling). The permanents that stayed are seen as they looked immediately before the event too (603.10: "the appearance of objects immediately prior to the event"; since item triggers-fixes-2, Dec 4): Drizzt Do'Urden's "if it had power greater than Drizzt's power", with Elesh Norn, Grand Cenobite (4/7, "Other creatures you control get +2/+2") dying, compares her 4 power with Drizzt's 5 before the event, so the ability doesn't trigger (before, his 3 after it, and he got a counter); as it resolves, Drizzt's ruling has the check made again against his power then. A delayed triggered ability's intervening "if" is an intervening "if" too (CR 603.4, 603.7): the compiler puts it in the trigger condition and the body (Fight for the Throne's "When the creature an opponent controls dies this turn, if you control your commander, you become the monarch.", before Dec 4 checked only as it resolved), and a delayed ability that looks back checks it against the game immediately before the event: Fight for the Throne's fight killing both the commander and the opponent's creature triggers the ability, which makes its controller the monarch only if they control their commander again as it resolves. The trigger condition of such an ability is checked against the same game, as CR 603.10 says outright (since the review of item triggers-fixes-2, Dec 4: Kraven the Hunter's "a creature an opponent controls with the greatest power among creatures that player controls dies" compares the creature with those dying with it). The permanents' appearance (`LookbackSnapshot::appearance`) is kept by a zone change that can be looked back at while a triggered ability that can look back and has an intervening "if" functions, or a delayed one waits (`may_look_back`; since the review of item triggers-fixes-2, Dec 4: before, while any triggered ability with an intervening "if" functioned, and never for a delayed one), and, since item triggers-fixes-3 (Dec 4), while one that can look back has a trigger condition that reads other permanents (`lookback_reads::reads_other_permanents`: an aggregate over permanents, a comparison with another object, another object's characteristic): Kraven the Hunter, with an opponent's Lord of Atlantis dying beside a Grizzly Bears while the Lord's other Merfolk stays, compares the Bears with the Merfolk as the Lord pumped it, and doesn't trigger (before, it saw the Merfolk without the Lord and triggered for the Lord and the Bears). A permanent that left in a later batch of the same events (an "instead" instruction in the middle of an event splits it) is seen as it was immediately before the batch, as one that stayed is (since item triggers-fixes-3; before, as it last existed when it left), still as the object that left, with its last known status (attacking, blocking, enchanted or equipped as it last existed, CR 608.2h; since the review of item triggers-fixes-3, Dec 4: before, a creature that was attacking was seen as removed from combat, as it was when it left, CR 506.4, so "if you control an attacking creature" didn't see it); one that left in the batch keeps its last known information. A delayed triggered ability on a "one or more" batch ("Whenever that creature deals combat damage this turn, if this spell was kicked, ...", Vigorous Charge) checks its intervening "if" for each group of events it would trigger for, as it triggers (CR 603.4; since item triggers-fixes-3: before, only as it resolved, so cast unkicked its ability went on the stack and did nothing), against the game immediately before the events when it looks back, and its events that look back are matched against that game too; one that triggers only once (no stated duration, CR 603.7b) is used up only by a group that meets its "if", as a delayed ability matched event by event is (other than "at the beginning of" ones, which the next such step uses up either way; no card in the pool has such a batch ability; that reading is registered on its own as `once-only-delayed-trigger-waits-past-a-false-intervening-if`, since work item register-sweep-6). Engine limits: a batch's events use the appearance of its first zone change that kept one; the appearance is kept only when such an ability functions or waits as the zone change happens (an ability that starts functioning later in the same events doesn't have it); the conditions told apart as reading other permanents are those forms (Syr Vondam, Sunstar Exemplar's "while its power is 4 or greater", about the leaving permanent itself, keeps it too, at no difference but the cost). Phasing from the batch of the event on is undone too (since the review of item register-sweep-5, Dec 4; before, it wasn't): a permanent phased out "until" a permanent leaves the battlefield phases in immediately after that event (CR 610.4), and before it the permanent was treated as though it didn't exist (702.26b), so Lifeline doesn't trigger when Planar Cleansing destroys it, Oubliette and the only creature at once, though Oubliette's creature has phased in by the time the engine looks for triggers (Oubliette's ruling: "it phases in immediately after Oubliette leaves the battlefield"); what phased in with such a permanent, attached to it (702.26g), is left out with it, and a permanent that phased out in those events is seen as it was before.
- Alternatives: Check the condition immediately after the event, for every ability (the engine before Dec 4): Lifeline wouldn't trigger when every creature dies at once, so a creature put onto the battlefield in response couldn't bring them back; the same visible outcome as the ruling's in every game without such a response.
- Why: 603.10 makes the game look back "to determine if those abilities trigger", and the intervening "if" is part of whether an ability triggers (603.4: "The ability triggers only if it is"). Two rulings suppose the ability triggered when the permanents the condition is about left the battlefield at the same time as the event: Lifeline's 2010 ruling explains why nothing returns by the check "at the time the ability resolves" (under the other reading the explanation would be that it never triggers), and Attendant of Vraska's 2018 ruling speaks of the ability resolving when "Vraska left the battlefield at the same time as Attendant of Vraska", which only the check against the game immediately before the event lets it trigger for. Bridge from Below's ruling looks at the game "immediately before a creature dies" for whether its abilities (with their intervening "if" about the card itself) trigger, and Kodama of the Center Tree's has the game state "referenced immediately before" for a leaves-the-battlefield trigger's X. No rule says in so many words which moment the trigger-time check of a look-back ability uses, so the entry stays provisional.
- Affects: Lifeline, Attendant of Vraska, Drizzt Do'Urden (a creature that pumped him dying), Kraven the Hunter (a trigger condition comparing with the permanents that stayed), Vigorous Charge (a delayed "one or more" batch ability's intervening "if"; the only one in the pool, by a compile of the 32,111 cards of docs/verified-cards.tsv), Fight for the Throne and Xira, the Golden Sting (delayed abilities; Xira's ruling, 2022-09-09: "The delayed triggered ability created as Xira's ability resolves will trigger even if Xira is no longer on the battlefield when that creature dies.") and Wretched Camel ("if you control a Desert or there is a Desert card in your graveyard"), the compiled abilities with such a condition about the battlefield (the pool was searched for leaves-the-battlefield, dies, sacrifice, leaves-a-graveyard, put-into-a-hand-or-library, countered, unattached and loses-the-game triggers with an intervening "if" about permanents); every other look-back ability with an intervening "if" about the permanents on the battlefield, or about the event's object (Urza's Miter's "if it wasn't sacrificed" reads the same either way).
- Code: `crates/mtg-engine/src/triggers.rs` (`battlefield_before`, `appearance_before`, `Game::eval_intervening` and `Game::looking_back_at`, used by `detect_triggers`, the delayed triggers' detection with `delayed_intervening`, and `check_batch_triggers`; `Game::lookback_battlefield`, `Game::lookback_appearance`); `crates/mtg-engine/src/actions.rs` (`Game::lookback_snapshot`, `LookbackSnapshot::appearance`, kept while `triggers::may_look_back` finds an ability that needs it); `crates/mtg-engine/src/eval.rs` (`Ctx::battlefield_before`, read by `objects_matching_anywhere`); `crates/mtg-engine/src/oracle/patterns/delayed_grammar.rs` (`referent_trigger`: a delayed ability's intervening "if", for "one or more" batches too); `crates/mtg-engine/src/lookback_reads.rs` (`reads_other_permanents`); `crates/mtg-engine/src/delayed_batches.rs` (`triggered_by_batch`: a delayed batch ability's intervening "if" and look-back).
- Tests: `tests/cards/m_lifeline.rs` (`creatures_dying_all_at_once_trigger_it_and_return_if_a_creature_entered_in_response`, `the_only_creature_dying_doesnt_trigger_it`); `tests/cr/r603_010_lookback_intervening_if.rs` (`attendant_of_vraska_dying_with_vraska_triggers_and_does_nothing`, `drizzt_compares_a_dying_elesh_norns_power_with_his_own_before_she_left`, `fight_for_the_throne_looks_back_at_a_commander_dying_in_the_fight`, `the_appearance_is_kept_only_for_an_intervening_if_that_can_look_back`); `tests/cards/register_sweep_5.rs` (`a_creature_phasing_in_as_oubliette_leaves_wasnt_there_for_lifelines_look_back`); `tests/cards/triggers_fixes_3.rs` (`unkicked_vigorous_charges_delayed_ability_doesnt_trigger`, `kicked_vigorous_charges_delayed_ability_triggers_and_gains_the_damage`, `a_copy_of_a_kicked_vigorous_charge_is_kicked_as_its_delayed_ability_triggers`, `kraven_sees_a_surviving_creature_as_the_dying_lord_pumped_it`, `kraven_triggers_for_each_creature_tied_for_the_greatest_power_dying`, `kraven_sees_a_creature_destroyed_by_a_later_mode_as_it_was_before_the_first`, `kraven_sees_a_creature_leaving_in_a_later_batch_as_it_was_before_the_first`, `a_creature_leaving_in_a_later_batch_is_still_attacking_for_the_look_back`).
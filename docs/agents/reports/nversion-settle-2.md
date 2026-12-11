# nversion-settle-2 — differential testing of state-based actions and trigger stacking against the clean-room reference

The engine's settle loop (`crates/mtg-engine/src/sba.rs` `Game::settle`/`check_sbas`,
`triggers.rs` `flush_events`/`check_state_triggers`/`put_triggers_on_stack`) was compared with the
clean-room reference `crates/mtg-settle-ref` (nversion-settle-1) on (a) every settle loop of the
engine's tests, (b) random two-player games, (c) random Free-for-All, Two-Headed Giant,
Commander, Archenemy and Planechase games and (d) stress boards recreating the reference's test
boards with real cards. Every disagreement was triaged against the CR text and the rulings of
the cards involved; the table below lists each with its class and evidence. The review (section
"Review" at the end) found two engine bugs among the gaps this report had listed — 603.3b's
second part (abilities that trigger on another ability triggering) and 613.7m for objects
attached together (which Role 704.5z keeps) — and fixed them; the numbers below are the
review's, with those fixes.

## Harness

- **Recording** (`crates/mtg-engine/src/settle_export.rs`, a new engine module; no dependency on
  the reference). `Game::settle` is now `settle_export::begin`, the unchanged loop
  (`settle_loop`) with four hook calls (`loop_top` after the events are flushed, `after_check`,
  `after_state_triggers`, `after_placement`) and `settle_export::end`; `flush_events_now` calls
  `settle_export::flushed` so the events a check processes itself (a player losing flushes them)
  are seen. The hooks do nothing unless a recording is on: a thread-local sink
  (`settle_export::set_sink`, used by the harness's games and stress boards) or
  `MTG_SETTLE_SNAPSHOT=<dir>` (read once through a `OnceLock`; every settle loop of a test that did
  something is appended to `<dir>/settle-<pid>.jsonl` with the test's name). A record holds, in
  order: the state before each check in the reference's `State` JSON (or a skip reason), with the
  waiting triggered abilities; what the check did (moves with their cause, tokens and copies
  ceasing, counters removed, unattachments, players losing and leaving, regeneration,
  protectors, sectors, speed — read from the check's events and a before/after diff); the state
  triggers found; the triggered abilities in the order they went on the stack, with those that
  triggered on one of them triggering and went on the stack in 603.3b's second part listed apart
  (`second`, as waiting abilities); and at the end the outcome, `did`, the priority holder and the
  cleanup flag.
- **Export.** Characteristics as the engine computed them, power and toughness less `+1/+1` and
  `-1/-1` counters (the reference adds those). What the engine evaluates is given as facts in the
  reference's vocabulary: "the legend rule doesn't apply to this" on an exempt permanent; "can't
  lose the game" / "don't lose for having 0 or less life" as an emblem of the player; an Aura's
  enchant restriction as "anything" or "nothing" for its host (the engine's full verdict, so "can't
  be enchanted [by other Auras]" counts). Translated: dies (a `Dies` whose text says "graveyard"
  becomes `put_into_graveyard_from_battlefield`), leaves the battlefield, put into a graveyard
  from the battlefield, sacrificed (and "whenever you sacrifice"), "whenever a player loses the
  game", becomes unattached, chapter abilities, undying and persist, "~ or another [quality]"
  (when the source has the quality), "when you control no [quality]"; Teysa Karlov's additional
  triggers; Lich's Mirror's loss replacement (recognized by its compiled shape); protection by
  color, card type and subtype; counter limits (704.5r); battle protector and combat status;
  sectors; start your engines; commander identity and 704.6d's "since the last check" flag;
  dungeons' venture marker; schemes and phenomena face up. Triggered abilities outside this list
  are listed untranslated, so per-step comparisons look only at abilities both sides know. States
  the vocabulary can't express are skipped by reason (below).
- **Comparison** (`crates/mtg-tools/src/settle_diff/`, `mtg-tools settle-diff`):
  - *Step by step*, from the engine's own state before each step: each check (`check_once`):
    actions as `move <obj> <cause> -> <zone>` (cause by rule class: put into a graveyard /
    destroyed / sacrificed / commander / other), `cease`, `counters`, `unattach`, `lost`, `left`,
    `regenerated`, `protector`, `sector`, `speed`, objects the check itself made named by the
    object they were (`^<old id>`); the triggered abilities the check triggered (source,
    controller, label, compared without case; only translated ones; not those of players who left
    in that check, which neither side puts on the stack, 800.4d); the game ending. State triggers
    (`triggers::detect_state`). Each placement (`triggers::put_on_stack`, with the engine's waiting
    abilities, untranslated ones included), against the engine's stack order; abilities the
    engine removed for lack of targets (603.3d) are left out of the reference's order; the
    second part's abilities are given to the reference as waiting abilities flagged
    `on_ability_triggering`, which it puts on the stack after the others.
  - *Whole loop*, when every state was exported, no untranslated ability triggered during the
    loop, no ability triggered as abilities were put on the stack, no ability was removed for lack
    of targets, no ability triggered on another ability triggering (the reference doesn't derive
    those, its reading 15), the engine didn't end the loop as endless (104.4b, which the reference
    doesn't model), and no characteristic the reference doesn't recompute (name, types, colors,
    P/T before counters, controller, statics, triggers, protections, enchant, ...) or player
    effect changed between checks: `settle` from the first state; final zone of every object, the
    abilities added to the stack in order, and the outcome, under the id mapping the two sides'
    zone changes give (both mint new ids, CR 400.7).
  - *Decisions* are replayed by `Replay` (a `Policy`): the legendary permanent or Role the engine
    kept, the protector and sector it chose, whether it moved a commander, and each player's
    order (by matching the engine's placed abilities). The answers the reference used are written
    as `answers` in the dumped inputs (its decision order), so `settle-ref < input.json`
    reproduces a dumped step with `Scripted`.
  - `known.rs` moves disagreements a registered reading or a named harness limit explains out of
    the unexplained count, each by its exact shape and, for the triggered abilities a replacement
    changed, only when the replacement's move was seen in the same loop; `games.rs` (b, c);
    `stress.rs` (d, also the `cargo test` test `settle_diff::stress::tests::stress_boards_agree`,
    under a second). An error (the reference failing on an input) names its record and is dumped
    like a disagreement; the run then exits 1 too.

How to run (also in `crates/mtg-settle-ref/README.md`, "Differential harness"; CLAUDE.md has the
command lines):

```sh
cargo run --release -p mtg-tools -- settle-diff --stress
cargo run --release -p mtg-tools -- settle-diff --games 300 --seed 1000 --jobs 2 [--variant two-player|free-for-all|two-headed-giant|commander|archenemy|planechase]
MTG_SETTLE_SNAPSHOT=$PWD/target/settle-snap cargo test -p mtg-engine
cargo run --release -p mtg-tools -- settle-diff --snapshots target/settle-snap
# --show N, --dump DIR, --record FILE (re-run one dumped record), --show-known, --quiet
```
The game pool (built once, ~110 s): 8,479 fully supported paper spells whose compiled abilities
the settle loop reads (or whose types the state-based actions read: legendary, world, Aura,
Equipment, Saga, planeswalker, battle), 111 planes and phenomena, 69 schemes.

## States compared and skipped

"Loops" are settle loops that did something (a check performed an action, or abilities were put
on the stack); "steps" are checks, state-trigger checks and placements compared, plus whole loops.

| Corpus | Loops | Agree | Explained | Unexplained | Steps compared | Whole loops compared | Steps skipped | Whole loops not compared |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| (a) every settle loop of `cargo test --workspace` with `MTG_SETTLE_SNAPSHOT` (the review's run on its merge of origin, 484 MB of records) | 46,878 | 46,878 | 133 | 0 | 266,428 | 44,656 | 591 | 2,222 |
| (b) 300 two-player games (seeds 1000–1299; each kind of game `--variant`, from seed 1000) | 1,278 | 1,278 | 12 | 0 | 7,119 | 1,140 | 23 | 138 |
| (c) 100 Free-for-All games (4 players) | 165 | 165 | 4 | 0 | 926 | 141 | 2 | 24 |
| (c) 100 Two-Headed Giant games | 172 | 172 | 3 | 0 | 967 | 148 | 2 | 24 |
| (c) 100 Commander games | 510 | 510 | 2 | 0 | 2,898 | 462 | 11 | 48 |
| (c) 100 Archenemy games (1 v 3) | 2,165 | 2,165 | 17 | 0 | 11,580 | 2,014 | 87 | 151 |
| (c) 100 Planechase games | 1,502 | 1,502 | 8 | 0 | 8,496 | 1,355 | 39 | 147 |
| (d) stress boards (37 boards) | 37 | 37 | 0 | 0 | 169 | 30 | 0 | 7 |

(The "agree" column counts loops whose only differences are explained ones; "explained" counts
loops by explanation, a loop with two counting twice. Every row is the review's run with its
final binaries: (b) and (c) give the implementer's numbers again, Archenemy included, whose one
unexplained loop in the implementer's run — Kalitas exiling a creature by a replacement whose
cause the engine records as "other" — is now explained; the totals didn't move with the 603.3b and
613.7m fixes. Every run exits 0: no unexplained disagreement and no error.) Earlier
rounds, before the fixes below: 14 games (3 disagreeing loops), 140 games (110), 200 games (10),
test settles 46,603 (81, then 25, then 12, then 4).

Skip reasons, (a) (a state is counted under the first construct that stops it): 591 — limited range of
influence 174, additional-trigger effects other than Teysa's 238 (any event 158, damage 26, dying
with another filter 16, entering/casting 20, turned face up 12, draws 6), Aura attached to a
card outside the battlefield (Animate Dead) 42, loss replacements other than Lich's Mirror's 40,
bestowed Aura 29, Emperor 14, static regeneration 11, Grand Melee 10, lethal damage by power 6,
protection that doesn't remove what's attached 6, Equipment attached to a creature it can't
equip by its own restriction or another effect 6 (Gate Smasher 3, Bonesplitter 1, O-Naginata 1,
Siege Engine 1), Vanguard 4, planeswalker kept at 0 loyalty 4, legendary permanent with several
names 3, lethal damage only from one source 2, protection on a player with Auras attached 2.
Explained, (a), by id (a loop can count under several): replacement effects on zone changes 71,
counters on a permanent leaving 55, `aura-equipment-legal-as-each-subtype` 4, Lich's Mirror's
choice 2, sector on a permanent leaving 1. Whole loops not compared, (a), 2,222: an untranslated
ability triggered during the loop 1,271 (mostly state triggers with intervening "if" clauses:
the Urza's block "if ~ is an enchantment, it becomes a creature" enchantments — Lurking Jackals,
Hidden Predators, Veiled Crocodile, Opal Avenger — alone 1,005; delayed triggers 38), an ability
removed for lack of targets 375, a skipped state 313, characteristics changed 200, an ability
triggered on another ability triggering (603.3b's second part, placed in the same placement since
the review's fix) 26, an ability triggered during placement (ward, heroic) 18, players changed
(Lich's Mirror's life total) 16, an endless loop the engine ended in a draw (104.4b: Lich's Mirror
controlled by a player who doesn't own it; Scalelord Reckoners targeting each other) 2, a player
effect changed 1.

Skip reasons, (b) and (c) together, 164 steps: static regeneration ("Regenerate" as a static
replacement, which the reference can't express) 124, other additional-trigger effects (any
event, "whenever a creature dies" with another source filter, turned face up) 31, replacement
effect on losing the game other than Lich's Mirror's 6, protection that doesn't remove what's
attached (702.16n, p) 2, bestowed Aura 1.

Whole loops not compared, (b) and (c), 532: an ability removed for lack of targets (603.3d; e.g. a
Saga's final chapter ability with no target, then the Saga is sacrificed) 303, a skipped state 79,
characteristics changed between checks (a lord or a count-based P/T that the reference doesn't
recompute) 76, an untranslated ability triggered during the loop 63 ("whenever one or more
creatures die" batches, intervening "if" clauses, "dealt damage by ~ this turn", delayed
triggers, graveyard abilities, ...), an ability triggered as abilities were put on the stack
(targets: ward, heroic) 6, players changed (Lich's Mirror's life total) 5.

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv) harness or
translation limit.

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Unrooted Ancestor exiled instead of dying (b, seed 12) | actions, final zones | iv | A replacement effect on the zone change (Rest in Peace, finality counters — CR 122.1h "If this permanent would be put into a graveyard from the battlefield, exile it instead" —, Kalitas, "exile it instead"): the reference models no replacement but regeneration (README "Not covered"). The export flags such effects (`zone_replacements`, `destroy_replacements`); `known.rs` counts the destination, and the dies triggers the reference finds for what the engine sent elsewhere, under the named limit. |
| 2 | Quicksilver, Pietro Maximoff with lethal and deathtouch damage (b, seed 14) | actions | iv | The reference's rule string for a removal with several rules is "704.5g+704.5h"; the normalization read only single rules. Fixed (destroy when every rule is g or h). |
| 3 | Surrender Your Thoughts set aside; Reality Shaping (b, Archenemy, Planechase) | actions, final zones | iv | The reference models the scheme and planar decks as zones; they're in the command zone (CR 904.4 "All scheme cards remain in the command zone throughout the game, both while they’re part of a scheme deck and while they’re face up.", 901.4 the same for planes and phenomena), where the engine makes a new object without a zone-change event. Both are now "set aside". |
| 4 | Fortitude put into a graveyard as an Aura (b, Commander) | triggered | iv | The engine's `Dies` is "put into a graveyard from the battlefield" with a filter; the export translated it as the reference's `dies`, which then required a creature. Now translated by the card's words; see also #13. |
| 5 | Pia, Determined Rebuilder to the command zone (b, Commander) | final zones (loop) | iv | The commander decision was replayed by object id; in the whole loop the reference's new ids aren't the engine's. Now also by owner. |
| 6 | Panicked Bystander, Bogardan Firefiend exiled by a replacement (b) | triggered | iv | As #1: the reference sees them die. Counted under the zone-replacement limit. |
| 7 | Crab Umbra (b, seed 29) | actions | iv | Umbra armor (702.89a) replaced the destruction. Flagged and counted (`known::UMBRA_ARMOR`). |
| 8 | Afiya Grove and a creature with ward (b, Commander) | stack order (loop) | iv | Ward triggered as the upkeep abilities chose their targets (603.3d), during placement; outside the reference's model. Whole loops with an ability triggered during placement aren't compared. |
| 9 | Shimatsu the Bloodcloaked (b, Archenemy) | actions | iv | 704.5q on a permanent the same check puts into a graveyard: the reference removes and logs the counters (its reading 18), the engine leaves them with the permanent, whose counters cease to exist with it (122.2, 400.7). Last known information is from before the check either way (704.8), and no in-scope card triggers on counters removed from another permanent (Cloudsculpt Armorer is digital-only; Protean Hydra's ability triggers on +1/+1 counters removed from itself, but it doesn't look back in time, 603.10, so a Hydra leaving in that check couldn't trigger either way — the review's check), so nothing observes it. Counted (`known::COUNTERS_ON_LEAVING`, 55 test loops). |
| 10 | A player leaving the game (b, Archenemy) | actions | iv | Objects in libraries and abilities on the stack were in the engine's before-state but not exported. Left out of both. |
| 11 | The Triumph of Anax (b, seed 1065) | final zones (loop) | iv | Its final chapter ability had no legal target and the engine removed it (603.3d), so the Saga was sacrificed; the reference, given the ability, kept it waiting. Whole loops with a removed ability aren't compared. |
| 12 | Cho-Manno's Blessing, White Ward, Benevolent Blessing, Holy Strength, Flickering Ward (b; a) | actions | iv | "This effect doesn't remove [this Aura / Auras]" (702.16n, 702.16p): the reference would unattach. Such states are skipped by reason. |
| 13 | Rat Mantle, a Kindred Rat Aura, put into the graveyard with Hungry Lynx's "Whenever a Rat dies" (a, `r_p157_hungry_lynx`) | triggered | ii | CR 700.4 "The term dies means “is put into a graveyard from the battlefield.”" — any permanent; the reference required a creature (its `left_battlefield`). The engine's test already pins its side ("The Rat Aura "died": the Lynx's last ability triggers."). Fixed in the reference (a creature dying is still what Teysa Karlov's additional triggers count); test `cr603_117_loop.rs::r700_4_a_noncreature_permanent_dies_when_put_into_a_graveyard_from_the_battlefield`; README and model doc updated. Hungry Lynx's rulings (all six, 2017-08-25) say nothing against it; one supports it for tokens: "Tokens that are sacrificed or destroyed are put into their owner’s graveyard before ceasing to exist. If the token was a Rat, Hungry Lynx’s last ability will trigger." |
| 14 | Pacifism made a creature (`r303_enchantments`), Rancor and Holy Strength under March of the Machines and Mycosynth Lattice (a) | actions, triggered | ii | An attached Aura that's also a creature: the engine unattaches it (704.5p) and the next check puts it into the graveyard (704.5m); the reference did both in one check (its reading 4). CR 303.4d "An Aura that’s also a creature can’t enchant anything. If this occurs somehow, the Aura becomes unattached, then is put into its owner’s graveyard." and the rulings Mycosynth Lattice (2009-10-01) "The Lattice’s first ability causes Auras to become artifacts. Combined with March of the Machines from the Mirrodin set, this can then make those Auras become creatures. An Aura that’s also a creature can’t enchant anything. It’s unattached the next time state-based actions are checked, and then immediately put into its owner’s graveyard as a second state-based action." and Encroaching Mycosynth (2023-02-04, the same words) side with the engine. Fixed in the reference; test `cr704_sbas.rs::r704_5m_an_aura_creature_becomes_unattached_and_goes_to_the_graveyard` now expects two checks and cites both rulings; README reading 4 rewritten. (Rancor's one ruling, 2018-03-16, and March of the Machines's five, 2004–2009, don't address it; Pacifism and Holy Strength have none.) |
| 15 | Wild Growth and Curse of the Pierced Heart as Aura Equipment; Darksteel Garrison as a Fortification Equipment (a, `r704_005n_several_attachment_subtypes`) | actions, final zones | iii | The engine: legal as each attachment subtype; an Aura Equipment legal as an Aura but not as an Equipment becomes unattached (704.5n), then goes to the graveyard (register `aura-equipment-legal-as-each-subtype`, provisional). The reference: an Aura Equipment follows the Aura rules only, and a Fortification Equipment is legal as either. Both are readings of rules that don't address the case; the entry now lists the reference's readings as alternative (e); counted under that id (4 test loops). |
| 16 | Animate Artifact on a permanent that can't be enchanted; Consecrate Land; "can't be enchanted by other Auras" (a) | actions | iv | The export gave the Aura's enchant restriction from its enchant ability only; 303.4c's "and other applicable effects" are the engine's. Now the engine's full verdict. |
| 17 | Gate Smasher, O-Naginata, Arna Kennerud's Aura token (a) | actions | iv | An Equipment's own restriction ("Equip only to a creature with toughness 4 or greater", power 3 or greater): the reference knows only 301.5c. Such states are skipped by reason (with the card's name). A first version of the skip also caught Equipment pointing at a host that had left (a stale id; both sides unattach it): fixed. |
| 18 | Have a Bite, Biblioplex Tomekeeper, Ennis (prepared copies, a; Oracle's Gift, b) | actions | iv | 722.3c "This copy remains in exile for as long as the prepared permanent remains on the battlefield and has the prepared designation. ... This is an exception to rule 704.5e." The reference predates prepare. Prepared copies aren't exported. |
| 19 | A player losing the game in the same check their creatures die (a, `r_p005_dies`, `r_p044_too_late`, `r_p046_life`, `r_p050_triggers`, `r_p162`, `r_p211_enrage`, ...: 30 loops) | actions, triggered, final zones | iv | Three harness gaps, no engine or reference difference: the check's events were processed during the check (a player losing), so the moves looked like moves without an event (now captured, `settle_export::flushed`); objects the check made and then removed as their owner left the game (800.4a) are now named by the object they were on both sides; the dies abilities of the player who left trigger in the reference and are then not put on the stack (800.4d) while the engine doesn't keep them waiting — the same outcome; triggers of players who left in that check aren't compared. |
| 20 | Space sculptor: a creature dying in the check isn't given a sector (a, `k702_158_space_sculptor`) | actions | iv | The reference also gives a sector (704.5u) to a permanent the same check moves; the designation leaves with it and last known information is from before the check (704.8). Unobservable; counted (`known::SECTOR_ON_LEAVING`). |
| 21 | Lich's Mirror and a creature dying in the same check (a, `r_residue_misc_2c_replacement`; d) | actions, triggered | iv | Lich's Mirror's ruling (2008-10-01): "If, during a check of state-based actions, you'd lose the game at the same time a creature you own would be put into your graveyard (...), that creature's controller has a choice to make." The engine asks; the reference always takes the graveyard (README "Not covered"). The stress board answers "graveyard"; elsewhere counted (`known::LICHS_MIRROR_CHOICE`). |
| 22 | Roots of All Evil, You Will Know True Suffering in Archenemy Commander (a, `r904_archenemy`, `r903_commander`) | actions | iv | The export set the reference's Archenemy flag only for `Variant::Archenemy`, not for `GameConfig::archenemy` (Archenemy Commander, 904.13). Fixed. |
| 23 | Dread Slaver and a Grizzly Bears given undying (a, `r_p197_misc`) | triggered | iv | A granted keyword's text is "undying", the waiting ability is named "Undying": labels are now compared without case and undying/persist are labelled by the keyword. |
| 24 | Perilous Myr, Sengir, Command the Dreadhorde, Curse of Vengeance (a) | outcome (loop) | iv | The game was already over as the loop started; the export didn't say so. `game_over` is now exported. |
| 25 | Genesis of the Daleks, Hollow Husk, Chainer's Torment, Frail (a) | actions | iv | As #19 (events processed during the check). |
| 26 | Prowling Geistcatcher exiled by Kalitas (c, Archenemy seed 1024) | triggered | iv | As #1; the redirected move's cause is the replacement's ("other"). `known.rs` widened. |
| 27 | Lich's Mirror controlled by a player who doesn't own it (a, `r_p200_lichs_mirror::borrowed_lichs_mirror_loops_into_a_draw`; found by the review) | an error (whole loop) | iv | Every run on the test corpus printed "reference loop error: the loop didn't end within 10000 iterations" (`settle-diff` exits 1 on it), not in this report before the review. The ruling (2008-10-01): "An involuntary infinite loop will be created, and the game will end in a draw." The engine ends it after 1,000 checks in a draw (CR 104.4b); the reference doesn't model 104.4b (README "Not covered") and gives up. Whole loops the engine ended this way aren't compared (their checks are). |

No disagreement showed an engine bug: once the harness gaps (#2–#12, #16–#27) and the two
reference bugs (#13, #14) were fixed, every settle loop of the engine's tests, of the random
games over six kinds of game and of the stress boards agrees, step by step and, where the loop
stays inside the reference's vocabulary, as a whole, except for the differences `known.rs`
counts by name: one registered reading (#15) and five harness limits (#1/#6/#26 replacement
effects, #7 umbra armor, #9 counters and #20 sectors on a permanent leaving, #21 Lich's
Mirror's choice, which the engine offers and the reference doesn't). The review found two engine
bugs the harness couldn't show, in what this report listed as remaining gaps (both outside the
reference's model as exported): see "Review", items 1 and 2.

## The reference README's debatable reading 2 (704.5y while the battle is attacked)

The engine does the same as the reference: `battle::protector_sba` applies 704.5y (`Some(p) =>
!can_protect(g, b, p)`) without the attack condition it gives 704.5x. Registered provisional,
`protector-replaced-while-the-battle-is-attacked` (combat.md), with 310.11's reading as the
alternative; pinned by `tests/cr/r704_005y_protector_while_attacked.rs`
(`a_protector_who_cant_protect_the_battle_is_replaced_even_while_it_is_attacked`). Reaching the
state needs care: a Siege's protector who gains control of it changes its controller, which removes
it from combat (506.4 "A permanent is removed from combat if ... its controller or protector
changes"; Invasion of Segovia's ruling "if its controller changes in the middle of combat, it is
removed from combat"), so the test uses a battle with no battle type (protected by its controller,
310.9a) that becomes a Siege while P1's creature attacks it: P0 can't protect a Siege it controls
(310.12a), and the engine has P0 choose P1 while the creature still attacks. No printed battle
reaches it (all are Sieges).

## Register entries

New, provisional: **`protector-replaced-while-the-battle-is-attacked`** (combat.md). Rules quoted
there: 704.5y "If a battle’s protector is a player who can’t be its protector, that battle’s
controller chooses an appropriate player to become its protector. If no player can be chosen this
way, the battle is put into its owner’s graveyard. See rule 310, “Battles.”"; 704.5x "If a battle
has no player in the game designated as its protector and no attacking creatures are currently
attacking that battle, that battle’s controller chooses an appropriate player to be its protector
based on its battle type. If the battle has no battle type, its controller must be chosen. If no
player can be chosen this way, the battle is put into its owner’s graveyard. See rule 310,
“Battles.”"; 310.11 "If a battle that isn’t being attacked has no player designated as its
protector, or its protector is a player who can’t be its protector, its controller chooses an
appropriate player to be its protector. If no player can be chosen this way, the battle is put into
its owner’s graveyard. This is a state-based action (see rule 704)."; 310.9a, 310.12a, 506.4.
Rulings (Invasion of Segovia, all 2023-04-14), all those about protectors or combat: "A Siege's controller can't be its protector. If a
Siege's protector ever gains control of it, they choose a new player to be its protector. This is
a state-based action." / "In a multiplayer game, if the protector of a battle leaves the game and
that battle is not currently being attacked, its controller chooses a new protector for it as a
state-based action. If it is being attacked, its controller chooses a new protector for it once no
creatures are attacking it. This means that it continues to be attacked and can be dealt combat
damage as normal." / "If a battle that's being attacked somehow stops being a battle, it is removed
from combat. Similarly, if its controller changes in the middle of combat, it is removed from
combat." / "As a Siege enters the battlefield, its controller chooses an opponent to be its
protector." / "A battle can be attacked by all players other than its protector. Notably, this
means a Siege's controller can attack it." / "If a non-battle permanent that is already on the
battlefield become a copy of a Siege, its controller chooses one of their opponents to be that
battle's protector. However, it will most likely be put into its owner's graveyard because it has
no defense counters (see below)." / "Only creatures controlled by a battle's protector can block
creatures that are attacking that battle. This means a Siege's controller can never assign
creatures to block for it." / "Battles can't attack or block, even if one also becomes a
creature. If an attacking or blocking creature somehow becomes a battle in addition to being a
creature, it is removed from combat." (the last added by the review: it speaks of combat. Its
other 15 rulings concern defense counters, the Siege's intrinsic ability, copies, damage, Caetus
and convoke; the same 2023-04-14 texts are on 35 of the 36 battles in the data, Invasion of
Belenon having none; Grizzly Bears has none.) Readings: (A, the engine's and the reference's)
704.5y applies whether or not the battle is attacked; (B) 310.11's "that isn't being attacked"
governs both of its clauses, so the protector stays until no creature attacks the battle.

Changed: **`aura-equipment-legal-as-each-subtype`** (zones-objects.md, provisional, unchanged
decision): alternative (e) added — the reference's readings (an Equipment that is also an Aura
follows the Aura rules only, so 704.5n never applies to it; a Fortification that is also an
Equipment is legal attached to a permanent it could either fortify or equip). The rules and
rulings it quotes are unchanged (701.3a, 701.3b, 301.5, 301.5e, 303.4c, 303.4d, 303.4f, 303.4i,
704.5m, 704.5n; Bludgeon Brawl, Mycosynth Lattice 2009-10-01, Encroaching Mycosynth 2023-02-04,
Danitha Capashen; Wild Growth's one ruling (2004-10-04, "The additional mana is not an ability of
the land and is not something the land can produce.") and Curse of the Pierced Heart's none don't
address it).

Index regenerated (`mtg-tools interpretations --write`: 301 entries, 78 provisional, 0 problems
after the review's merge of origin).

## Engine changes

- `sba.rs`: `Game::settle` split into the recording calls and `settle_loop` (the loop as it was,
  plus four hook calls). `triggers.rs`: one call, `settle_export::flushed(&events)`, in
  `flush_events_now`. `lib.rs`: `pub mod settle_export`. No behavior change; all engine tests
  pass.
- New module `settle_export.rs`.
- Test `tests/cr/r704_005y_protector_while_attacked.rs` (1 test, `cr!("704.5y", "310.11",
  "310.12a")`, `interp!`).
- The review's two engine fixes (see "Review"): `triggers.rs` (`put_triggers_on_stack` puts
  the abilities that trigger on another ability triggering on the stack in 603.3b's second
  part, before the next check; `TRIGGERED_ABILITY_REMOVED`, `ability_that_triggered`,
  `triggers_on_an_ability_triggering`), `kw/trigger_events.rs` (Historian's Boon sees a removed
  final chapter ability), `actions.rs` (`order_simultaneous_attachments`) and `resolve.rs`
  (`Effect::Attach` uses it). Tests `tests/cr/r603_003b_trigger_on_a_removed_ability.rs` (3)
  and `tests/rulings/r_roles_attached_together.rs` (1). `settle_export.rs`: `loop_top` no
  longer recomputes characteristics once the game is over (the only thing the recording did
  to the game). Re-sweep (`mtg-sim --every-card --threads 2 --names`): the 52 cards
  whose Oracle text attaches several Auras or Equipment at once or triggers on an ability
  triggering (and, the pattern being loose, those making abilities trigger an additional time),
  104 games, 0 failures; `mtg-tools verified --fuzz-from ... --write` changes none of their
  tiers. The tier file isn't committed: regenerated from this run's structure logs it also
  raises 733 other cards from round-trip to verified, by tests other items merged — left for the
  coordinator, as nversion-replacement-2's review did.

## Reference changes (`crates/mtg-settle-ref`)

- `sba.rs` `find_attachments`: an attached Aura that's also a creature or battle is only
  unattached; the next check puts it into the graveyard (#14).
- `triggers.rs` `left_battlefield`: `dies` is any permanent put into a graveyard from the
  battlefield (700.4); additional triggers still count a creature dying (#13). `model.rs` doc.
- Tests: `cr704_sbas.rs` (the Aura creature test, two checks, two `ruling!`), `cr603_117_loop.rs`
  (`r700_4_...`, new). `cargo test -p mtg-settle-ref`: 146 tests pass.
- README: reading 4 rewritten, `dies` documented, a "Differential harness" section. The crate
  still depends only on `serde`/`serde_json` (dev: `mtg-data`).

## CR coverage

`mtg-tools cr-coverage --write docs/CR_COVERAGE.md` (the counting that excludes every
`crates/*-ref` crate, nversion-settle-1's tooling fix): 3,041 rules cited, 73 covered via
subrules, 52 exempt, **0 uncovered** of 3,166; 277 of 277 examples covered. The regenerated file
is identical to the committed one (re-run by the review after its merge: the same numbers). The
reference crates cite about 370 distinct rules (369 by the review's plain scan); every one is also
cited by an engine or API test, so excluding them uncovered no rule (the "before" number,
counting the reference crates, was the same 3,041 cited: their citations were all duplicates).
No rule is newly uncovered; no engine test or exemption was needed.

## Nightly recommendation

Run (b, c) and (d) nightly, (a) weekly or before milestones.
- (d) is in `cargo test` (under a second) and asserts no error, no skip and no unexplained
  disagreement over its 37 boards.
- (b, c): `settle-diff --games 300 --seed <date-derived> --jobs 2` (all six kinds of game rotate
  with the seed) takes about 2 minutes to build the card pool, then well under a second per game
  (the review's runs: 100 games of one kind with 2 jobs in 126–165 s including the pool, 300
  two-player games in 137 s); deterministic per seed. Its findings here were harness gaps; on the
  engine side it now agrees, so its value is regression detection for changes to `sba.rs`,
  `triggers.rs`, `multiplayer/` and the variants.
  `settle-diff` exits 1 on an unexplained disagreement or an error, so a nightly job can be
  `cargo run --release -p mtg-tools -- settle-diff --stress --games 300 --seed "$SEED" --jobs 2
  --quiet --dump target/settle-diff` with the dump directory as an artifact, the seed spaced as
  ci-2 spaced the layers-diff seeds (the run number times a million: the games are seeds S, S + 1,
  ...). Not added to `.github/workflows/` here (the CI items own them; docs/CI.md's "Not in CI"
  now says so).
- (a) needs the whole test suite run with `MTG_SETTLE_SNAPSHOT` (a full test build and run;
  484 MB of records) and about 10 seconds to compare (the review's measurement; the
  implementer's "15 minutes" was wrong); it had the richest signal (the two reference bugs, most
  harness gaps). It fits as a third variable on the weekly job's test run.

## Remaining gaps

- Skipped constructs (above): static regeneration, additional-trigger effects other than Teysa's,
  loss replacements other than Lich's Mirror's, protections that don't remove attachments,
  Equipment with their own restrictions, bestowed Auras, Auras on cards in graveyards, limited
  range of influence, Grand Melee, Emperor, Vanguard, lethal damage by power or from one source,
  planeswalkers kept at 0 loyalty, legendary permanents with several names.
- Abilities outside the vocabulary aren't compared when they trigger (batches such as "one or
  more creatures die", intervening "if" clauses, "dealt damage by ~ this turn", graveyard
  abilities, state triggers other than "you control no ..."); a whole loop with one isn't
  compared. Widening the reference (batches, intervening ifs given as values, more state
  conditions) would raise coverage.
- Replacement effects on zone changes and destruction are counted by name, not compared.
- Roles tied at the newest timestamp (the reference's reading 7) don't occur in the engine:
  objects entering or becoming attached together get distinct timestamps in the order their
  controllers choose (613.7m), which is the same choice (fixed by the review for objects attached
  together). The harness doesn't compare it (a decision of the engine before the check).
- The engine still sees an ability that triggers on another ability triggering as that ability
  is put on the stack, or removed from it, not as it triggers: one that is never put on the stack
  because its controller left the game (800.4d) triggers nothing in the engine, where by 603.2 an
  opponent's Aboleth Spawn could still copy it (a multiplayer-only case; Strict Proctor's ability
  would have nothing to counter). Not fixed: it needs a last-known-information object for a
  trigger that never reached the stack.
- No ability that triggers on another ability triggering is translated into the reference's
  vocabulary (it has `final_chapter_triggers`), so a whole loop with one isn't compared; its
  placement is.
- The priority holder is recorded but not compared (TestGame boards set it arbitrarily).

## Tests

`cargo test --workspace` passes on the review's merge of origin (65 test binaries, 35,736 tests,
0 failures, 6 ignored, none of them this item's), run with `MTG_SETTLE_SNAPSHOT` and
`MTG_STRUCTURE_LOG` set: it includes `settle_diff::stress::tests::stress_boards_agree` (37
boards), the 704.5y test, the review's 4 tests and the reference's 146 tests. `cargo build
--workspace --all-targets`: no warnings. `mtg-tools interpretations --check` (301 entries after
the merge, 78 provisional, 0 problems) and `rulings-coverage --check` pass; `cr-coverage` 0
uncovered.

## Review

The adversarial review (Dec 11) re-derived every classification from the CR text and every
ruling of the cards involved (all dates), mutation-checked the tests, and looked at what the
report listed as remaining gaps. It found two engine bugs there, both in the item's subject
(putting triggered abilities on the stack, CR 603.3b; and which of several Roles 704.5z
keeps), and fixed them.

### Reclassified

1. **"603.3b's second part" (a remaining gap) → engine bug, fixed.** 603.2 "Whenever a game
   event or game state matches a triggered ability’s trigger event, that ability
   automatically triggers."; 603.3b "... First, each player, in APNAP order, puts each
   triggered ability they control with a trigger condition that isn’t another ability
   triggering on the stack in any order they choose. ... Second, each player, in APNAP order,
   puts all remaining triggered abilities they control on the stack in any order they
   choose. Then the game once again checks for and performs state-based actions until none
   are performed, then abilities that triggered during this process go on the stack. ...";
   603.3d "... If a choice is required when the triggered ability goes on the stack but no
   legal choices can be made for it, or if a rule or a continuous effect otherwise makes the
   ability illegal, the ability is simply removed from the stack." The engine made an ability
   that triggers on another ability triggering (Historian's Boon, Strict Proctor, Aboleth
   Spawn, Firebender Ascension) trigger only once that ability was on the stack with its
   targets, and put it on the stack at the next placement, after a state-based action check,
   together with the abilities that triggered during the placement. Two observable
   differences, each pinned by a test on real cards that fails on the old engine:
   (a) the ability didn't trigger at all when the other was removed for want of a legal
   target — Historian's Boon with The Eldest Reborn's III and no creature or planeswalker card
   in a graveyard made no Angel; Firebender Ascension got no quest counter when Fiend Binder
   attacked a player with no creature (The Eldest Reborn's ruling, 2018-04-27: "A chapter
   ability is a triggered ability that triggers when a lore counter that is put on the Saga
   causes the number of lore counters on the Saga to become equal to or greater than the
   ability's chapter number.");
   (b) its controller ordered it together with a ward trigger the CR puts above it — Strict
   Proctor's ability went on the stack above Tomakul Honor Guard's ward trigger when Man-o'-War
   targeted the Guard (the CR: Man-o'-War's ability, then Strict Proctor's in the second part,
   then, after the check, ward). The rulings of the four cards (Strict Proctor 2021-04-16
   "Abilities that trigger when something else causes an ability to trigger will always go on
   the stack after the ability that caused them to trigger.", Aboleth Spawn 2022-06-10,
   Firebender Ascension 2025-10-02, Historian's Boon 2022-09-09, every other ruling of Fiend
   Binder, Man-o'-War, Tomakul Honor Guard and The Eldest Reborn) say nothing against either.
   Fix (`triggers.rs`): a triggered ability removed as it would be put on the stack reports
   `TRIGGERED_ABILITY_REMOVED`, which both "ability triggering" conditions accept
   (`ability_that_triggered`; Historian's Boon's in `kw/trigger_events.rs`); and
   `put_triggers_on_stack` puts such abilities on the stack, each player in APNAP order, right
   after the first part, before the next check (`triggers_on_an_ability_triggering`). A copy
   of an ability removed this way (Aboleth Spawn) is made from its last known information, as
   the engine already did for an ability countered first (Rings of Brighthearth's ruling).
   Tests: `tests/cr/r603_003b_trigger_on_a_removed_ability.rs` (3).
2. **"Roles tied at the newest timestamp ... the engine gives simultaneous objects distinct
   timestamps without asking anyone" (a remaining gap) → half wrong, half engine bug,
   fixed.** Roles that *enter* together are ordered by their controller as 613.7m says
   (`order_simultaneous_entries`; already tested: `r_s15_role_token.rs`, Parallel Lives).
   Roles that *become attached* together by one effect (Heavenly Blademaster's "attach any
   number of Auras and Equipment you control to it", Ardenn, Glamer Spinners, Bruna) got
   their new timestamps (613.7e "An Aura, Equipment, or Fortification receives a new
   timestamp at the time it becomes attached to an object.") in the engine's order, with no
   choice: 613.7m "If two or more objects would receive a timestamp simultaneously, such as by
   entering a zone simultaneously or becoming attached simultaneously, their relative
   timestamps are determined in APNAP order (see rule 101.4). Objects controlled by the active
   player (or owned by the active player, if they have no controller) have an earlier relative
   timestamp in the order of that player’s choice, followed by each other player in turn
   order." and the Role rulings (Monstrous Rage and every Role card, 2023-09-01): "If two or
   more Roles controlled by the same player become attached to a permanent at the same time
   (perhaps due to an effect such as that of Doubling Season), that player chooses which one
   to keep and which are put into their owners' graveyards." Heavenly Blademaster's three
   rulings (2018-07-13) don't bear on it. Fix: `Game::order_simultaneous_attachments`
   (`actions.rs`), used by `Effect::Attach`. Test:
   `tests/rulings/r_roles_attached_together.rs` (two Monster Roles moved by Heavenly
   Blademaster: the one P0 orders last is kept; fails on the old engine, which asked nothing).
   The reference's reading 7 (a tie resolved by the ruling's choice) and the engine's (the
   tie broken by the 613.7m order the same player chooses) give the same choices.

No other classification changed: the two reference bugs are the reference's (reverting
either fix fails its test, `r700_4_...` and `r704_5m_an_aura_creature_...`); the reading
`aura-equipment-legal-as-each-subtype` (alternative (e) added) and the new reading
`protector-replaced-while-the-battle-is-attacked` stay provisional; every harness-limit row
was re-derived:
- #9 counters on a permanent leaving: no paper card triggers on counters removed from
  another permanent (Cloudsculpt Armorer is Arena-only). Protean Hydra triggers on +1/+1
  counters removed from itself, but that ability doesn't look back in time (603.10's list),
  so a Hydra leaving in the same check couldn't see it either way; Chandra, Fire Artisan and
  Regenerations Restored count loyalty and time counters, which 704.5q/r don't remove here.
- #20 sectors: a sector is a designation of the permanent (702.158b), gone with it (400.7);
  Space Beleren's eight rulings say nothing more.
- #21 Lich's Mirror: the engine does offer the choice to the creature's controller (test
  `lichs_mirror_the_dying_creatures_controller_chooses_and_dies_triggers_follow`, ruling
  2008-10-01), so this is the reference's limit only.
- #19/#25 (events a check processes itself), objects made then removed in one check (800.4a)
  and 800.4d's triggers of leavers: harness bookkeeping; both sides do the same.
- #3 scheme and planar decks: 904.4, 901.4 (command zone).

### Checked

- The (a) comparison's one error, which the report left out: every run on the test corpus
  (the implementer's last included) printed "reference loop error: the loop didn't end within
  10000 iterations", and `settle-diff` exits 1 on an error. It's
  `r_p200_lichs_mirror::borrowed_lichs_mirror_loops_into_a_draw`: Lich's Mirror controlled by a
  player who doesn't own it (its ruling, 2008-10-01: "An involuntary infinite loop will be
  created, and the game will end in a draw."); the engine ends the loop after 1,000 checks in a
  draw (CR 104.4b), the reference doesn't model 104.4b (README, "Not covered") and gives up after
  10,000 iterations. A harness limit: such a loop is no longer compared as a whole (its 1,000
  checks still are), and an error now names its record in the output and is dumped with
  `--dump` like a disagreement.
- Recording off: with no sink and `MTG_SETTLE_SNAPSHOT` unset, every hook returns after one
  thread-local read (`begin`: the sink and the `OnceLock`ed directory; the four loop hooks:
  whether a record is open; `flushed`: one `try_borrow_mut`). Timing (release builds, nothing else
  running): 200 random-deck games (`mtg-sim --games 200 --seed 77 --random-decks`) took 86.6 s
  and 80.8 s with the hooks, 89.2 s and 91.4 s with the seven hook calls taken out (the base's
  code): no measurable cost, against a run-to-run noise of about 7%; the games' results were
  identical.
  Recording on: the only mutation was `loop_top`'s recompute of characteristics, which the
  check that follows does first anyway, except once the game is over (the loop stops before
  a check): now skipped then. `cargo test --workspace` passes with recording on.
- Tests: the new 704.5y test fails under reading B (an attack condition added to
  `protector_sba`); each new review test fails with its fix reverted (the part-two loop
  disabled fails the Strict Proctor test only, as it should).
- known.rs: the 133 explained loops of (a) listed (`--show-known`) and read: 71 replacement
  effects on zone changes (exile-instead effects, Rest in Peace, finality counters, Ugin's
  Nexus, Firestorm Phoenix, umbra armor destroying the Aura instead of its host, Emergence
  Auras), 55 counters on a permanent leaving (creatures killed by -1/-1 counters while they
  had +1/+1 counters), 4 Aura Equipment, 2 Lich's Mirror, 1 sector: each is what it's
  labelled. But the umbra-armor and destruction-replacement explanations accepted any
  difference of actions, triggered abilities, stack order or final zones in a loop where
  such an effect existed anywhere, the zone-replacement one a difference of cause alone, and
  the Lich's Mirror one any missing trigger: now a move must go elsewhere than the
  reference's graveyard, umbra armor and destruction replacements explain only moves of
  attached objects, their hosts and graveyard cards, and trigger differences only when such
  a move was seen in the same loop. The same 133 loops are explained after the change.
- Register: the protector entry's quotes checked against the CR text and the rulings of all
  36 battles in the data (the 2023-04-14 protector and combat rulings are on 35, with straight
  or curly apostrophes; Invasion of Belenon has none; the two "Battle — Control Point" cards
  are playtest cards legal nowhere): "Battles can't attack or block, even if one also becomes
  a creature. If an attacking or blocking creature somehow becomes a battle in addition to
  being a creature, it is removed from combat." speaks of combat and was missing; added, and
  the note on which cards carry the rulings corrected. `aura-equipment-legal-as-each-subtype`:
  every ruling of Wild Growth (1), Curse of the Pierced Heart (0), Darksteel Garrison (4),
  Bludgeon Brawl (4), Dan Lewis (11), Danitha (2), Mycosynth Lattice (4), Encroaching
  Mycosynth (2) read; alternative (e) is fair; nothing new.
- CR coverage: rerun, 3,041 cited, 73 via subrules, 52 exempt, 0 uncovered of 3,166; 277 of
  277 examples; the regenerated file is identical. The `*-ref` crates cite about 370 rules
  (369 by a plain scan), every one also cited outside them.
- Corpora re-run with the final binaries (the table above): (a) on the review's merge of
  origin, (b) and (c) per kind of game from seed 1000, (d) with two new boards (Historian's Boon
  and The Eldest Reborn's targetless final chapter; Strict Proctor's ability before ward):
  every loop agrees, 0 errors, every run exits 0. The explained loops of (b) and (c) (46) read:
  exile-instead replacements (Kalitas, Rest in Peace-like effects), their missing dies triggers,
  one umbra armor (an Aura destroyed instead of its creature), one counters-on-leaving.

### Changed by the review

- Engine: the two fixes above (`triggers.rs`, `kw/trigger_events.rs`, `actions.rs`,
  `resolve.rs`); `settle_export.rs`: no recompute once the game is over, the
  `on_ability_triggering` flag now true for every such ability (it missed Historian's Boon's
  custom condition and Aboleth Spawn's "of that creature" wrapper), and the second part's
  abilities listed per placement; `lib.rs` module order (`cargo fmt`).
- Tests: `tests/cr/r603_003b_trigger_on_a_removed_ability.rs` (3 tests; citing 603.2, 603.3b,
  603.3d, 714.2e, 714.4, 702.21a and The Eldest Reborn's and Strict Proctor's rulings) and
  `tests/rulings/r_roles_attached_together.rs` (1 test; 613.7e, 613.7m, 704.5z, 303.7a and the
  Role ruling).
- Harness: second-part abilities given to the reference; whole loops with them, or ended by
  104.4b, not compared; errors name and dump their record; `known.rs` explanations exact and
  evidence-based; two stress boards.
- Register: `protector-replaced-while-the-battle-is-attacked`'s ruling list completed; index
  and decisions log regenerated after the merge.
- Docs: the reference README (second-part abilities), docs/CI.md ("Not in CI": settle-diff
  landed, its schedule), this report (claims corrected: the engine asked for Roles entering
  together; the comparison of (a) takes about 10 s; the (a) error; numbers).
- Not changed: the tier file (see "Engine changes": the re-sweep moved none of the 52 cards).

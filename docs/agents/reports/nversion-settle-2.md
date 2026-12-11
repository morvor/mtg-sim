# nversion-settle-2 — differential testing of state-based actions and trigger stacking against the clean-room reference

The engine's settle loop (`crates/mtg-engine/src/sba.rs` `Game::settle`/`check_sbas`,
`triggers.rs` `flush_events`/`check_state_triggers`/`put_triggers_on_stack`) was compared with the
clean-room reference `crates/mtg-settle-ref` (nversion-settle-1) on (a) every settle loop of the
engine's tests, (b) random two-player games, (c) random Free-for-All, Two-Headed Giant,
Commander, Archenemy and Planechase games and (d) stress boards recreating the reference's test
boards with real cards. Every disagreement was triaged against the CR text and the rulings of
the cards involved; the table below lists each with its class and evidence.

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
  triggers found; the triggered abilities in the order they went on the stack; and at the end the
  outcome, `did`, the priority holder and the cleanup flag.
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
    engine removed for lack of targets (603.3d) are left out of the reference's order.
  - *Whole loop*, when every state was exported, no untranslated ability triggered during the
    loop, no ability triggered as abilities were put on the stack, no ability was removed for lack
    of targets, and no characteristic the reference doesn't recompute (name, types, colors, P/T
    before counters, controller, statics, triggers, protections, enchant, ...) or player effect
    changed between checks: `settle` from the first state; final zone of every object, the
    abilities added to the stack in order, and the outcome, under the id mapping the two sides'
    zone changes give (both mint new ids, CR 400.7).
  - *Decisions* are replayed by `Replay` (a `Policy`): the legendary permanent or Role the engine
    kept, the protector and sector it chose, whether it moved a commander, and each player's
    order (by matching the engine's placed abilities). The answers the reference used are written
    as `answers` in the dumped inputs (its decision order), so `settle-ref < input.json`
    reproduces a dumped step with `Scripted`.
  - `known.rs` moves disagreements a registered reading or a named harness limit explains out of
    the unexplained count; `games.rs` (b, c); `stress.rs` (d, also the `cargo test` test
    `settle_diff::stress::tests::stress_boards_agree`, under a second).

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
| (a) every settle loop of `cargo test --workspace` with `MTG_SETTLE_SNAPSHOT` (final run, 484 MB of records) | 46,817 | 46,817 | 133 | 0 | 266,175 | 44,604 | 592 | 2,213 |
| (b) 300 two-player games (seeds 1000–1299) | 1,278 | 1,278 | 12 | 0 | 7,119 | 1,140 | 23 | 138 |
| (c) 100 Free-for-All games (4 players) | 165 | 165 | 4 | 0 | 926 | 141 | 2 | 24 |
| (c) 100 Two-Headed Giant games | 172 | 172 | 3 | 0 | 967 | 148 | 2 | 24 |
| (c) 100 Commander games | 510 | 510 | 2 | 0 | 2,898 | 462 | 11 | 48 |
| (c) 100 Archenemy games (1 v 3) | 2,165 | 2,165 | 17 | 0 | 11,580 | 2,014 | 87 | 151 |
| (c) 100 Planechase games | 1,502 | 1,502 | 8 | 0 | 8,496 | 1,355 | 39 | 147 |
| (d) stress boards (35 boards) | 35 | 35 | 0 | 0 | 158 | 30 | 0 | 5 |

(The "agree" column counts loops whose only differences are explained ones. The Archenemy run
showed one unexplained loop with the binary of that run — Kalitas exiling a creature by a
replacement whose cause the engine records as "other"; `known.rs` was widened to any cause and the
dumped record now compares as explained.) Earlier rounds, before the fixes below: 14 games (3
disagreeing loops), 140 games (110), 200 games (10), test settles 46,603 (81, then 25, then 12,
then 4).

Skip reasons, (a) (a state is counted under the first construct that stops it): 592 — limited range of
influence 175, additional-trigger effects other than Teysa's 247 (any event 158, damage 26, dying
with another filter 16, entering/casting 20, turned face up 12, draws 6, ...), Aura attached to a
card outside the battlefield (Animate Dead) 42, loss replacements other than Lich's Mirror's 40,
bestowed Aura 29, Emperor 14, static regeneration 11, Grand Melee 10, lethal damage by power 6,
protection that doesn't remove what's attached 6, Equipment attached to a creature it can't
equip by its own restriction or another effect 6 (Gate Smasher 3, Bonesplitter 1, O-Naginata 1,
Siege Engine 1), Vanguard 4, planeswalker kept at 0 loyalty 4, legendary permanent with several
names 3, lethal damage only from one source 2, protection on a player with Auras attached 2.
Explained, (a), by id (a loop can count under several): replacement effects on zone changes 71,
counters on a permanent leaving 55, `aura-equipment-legal-as-each-subtype` 4, Lich's Mirror's
choice 2, sector on a permanent leaving 1. Whole loops not compared, (a), 2,213: an untranslated
ability triggered during the loop 1,270 (mostly state triggers with intervening "if" clauses:
the Urza's block "if ~ is an enchantment, it becomes a creature" enchantments — Lurking Jackals,
Hidden Predators, Veiled Crocodile, Opal Avenger — alone 1,005; delayed triggers 38), an ability removed for lack of targets 375,
a skipped state 313, characteristics changed 198, an ability triggered during placement 40,
players changed (Lich's Mirror's life total) 16.

Skip reasons, (b) and (c) together, 164 steps: static regeneration ("Regenerate" as a static
replacement, which the reference can't express) 124, other additional-trigger effects (any
event, "whenever a creature dies" with another source filter, turned face up) 31, replacement
effect on losing the game other than Lich's Mirror's 6, protection that doesn't remove what's
attached (702.16n, p) 2, bestowed Aura 1.

Whole loops not compared, (b) and (c), 532: an ability removed for lack of targets (603.3d: a
Saga's final chapter ability with no target, then the Saga is sacrificed) 303, characteristics
changed between checks (a lord or a count-based P/T that the reference doesn't recompute) 76, a
skipped state 70, an untranslated ability triggered during the loop 58 ("whenever one or more
creatures die" batches, intervening "if" clauses, "dealt damage by ~ this turn", delayed
triggers, graveyard abilities, ...), an ability triggered as abilities were put on the stack
(targets: ward, heroic) 5, players changed (Lich's Mirror's life total) 0 in games, 2 in (d).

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
| 9 | Shimatsu the Bloodcloaked (b, Archenemy) | actions | iv | 704.5q on a permanent the same check puts into a graveyard: the reference removes and logs the counters (its reading 18), the engine leaves them with the permanent, whose counters cease to exist with it (122.2, 400.7). Last known information is from before the check either way (704.8), and no in-scope card triggers on counters removed from another permanent (Cloudsculpt Armorer is digital-only), so nothing observes it. Counted (`known::COUNTERS_ON_LEAVING`, 55 test loops). |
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

No engine bug was found: once the harness gaps (#2–#12, #16–#26) and the two reference bugs
(#13, #14) were fixed, every one of the 46,000+ settle loops of the engine's tests, the 5,800
loops of 800 random games over six kinds of game and the 35 stress boards agree, step by step and,
where the loop stays inside the reference's vocabulary, as a whole, except for the differences
`known.rs` counts by name: one registered reading (#15) and five harness limits (#1/#6/#26
replacement effects, #7 umbra armor, #9 counters and #20 sectors on a permanent leaving,
#21 Lich's Mirror's choice).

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
Rulings (Invasion of Segovia, all 2023-04-14; every Siege of March of the Machine has the same
texts), all those about protectors or combat: "A Siege's controller can't be its protector. If a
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
creatures to block for it." (Its other 15 rulings concern defense counters, the Siege's intrinsic
ability, copies, damage, Caetus and convoke; Grizzly Bears has none.) Readings: (A, the engine's
and the reference's) 704.5y applies whether or not the battle is attacked; (B) 310.11's "that
isn't being attacked" governs both of its clauses, so the protector stays until no creature attacks
the battle.

Changed: **`aura-equipment-legal-as-each-subtype`** (zones-objects.md, provisional, unchanged
decision): alternative (e) added — the reference's readings (an Equipment that is also an Aura
follows the Aura rules only, so 704.5n never applies to it; a Fortification that is also an
Equipment is legal attached to a permanent it could either fortify or equip). The rules and
rulings it quotes are unchanged (701.3a, 701.3b, 301.5, 301.5e, 303.4c, 303.4d, 303.4f, 303.4i,
704.5m, 704.5n; Bludgeon Brawl, Mycosynth Lattice 2009-10-01, Encroaching Mycosynth 2023-02-04,
Danitha Capashen; Wild Growth's one ruling (2004-10-04, "The additional mana is not an ability of
the land and is not something the land can produce.") and Curse of the Pierced Heart's none don't
address it).

Index regenerated (`mtg-tools interpretations --write`: 300 entries, 77 provisional, 0 problems
after the merge).

## Engine changes

- `sba.rs`: `Game::settle` split into the recording calls and `settle_loop` (the loop as it was,
  plus four hook calls). `triggers.rs`: one call, `settle_export::flushed(&events)`, in
  `flush_events_now`. `lib.rs`: `pub mod settle_export`. No behavior change; all engine tests
  pass.
- New module `settle_export.rs`.
- Test `tests/cr/r704_005y_protector_while_attacked.rs` (1 test, `cr!("704.5y", "310.11",
  "310.12a")`, `interp!`).
- No engine bug was found, so no fix and no card re-sweep.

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
is identical to the committed one. The reference crates cite 372 distinct rules; every one is also
cited by an engine or API test, so excluding them uncovered no rule (the "before" number,
counting the reference crates, was the same 3,041 cited: their citations were all duplicates).
No rule is newly uncovered; no engine test or exemption was needed.

## Nightly recommendation

Run (b, c) and (d) nightly, (a) weekly or before milestones.
- (d) is in `cargo test` (under a second) and asserts no error, no skip and no unexplained
  disagreement over its 35 boards.
- (b, c): `settle-diff --games 300 --seed <date-derived> --jobs 2` (all six kinds of game rotate
  with the seed) takes about 2 minutes to build the card pool, then well under a second per game
  (10 two-player games with 2 jobs took 2 s after the pool); deterministic per seed. Its findings here were harness gaps; on the engine side it now agrees, so its value is
  regression detection for changes to `sba.rs`, `triggers.rs`, `multiplayer/` and the variants.
  `settle-diff` exits 1 on an unexplained disagreement or an error, so a nightly job can be
  `cargo run --release -p mtg-tools -- settle-diff --stress --games 300 --seed "$SEED" --jobs 2
  --quiet --dump target/settle-diff` with the dump directory as an artifact (not added to
  `.github/workflows/nightly.yml` here: ci-2 owns it).
- (a) needs the whole engine test suite run with `MTG_SETTLE_SNAPSHOT` (a full test build; here
  about 70 minutes including the run, ~480 MB of records) and about 15 minutes to compare; it had
  the richest signal (the two reference bugs, most harness gaps).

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
- Roles tied at the newest timestamp (the reference's reading 7, a choice per Witch's Mark's
  ruling) never occur in the engine, which gives simultaneous objects distinct timestamps without
  asking anyone (613.7m says the active player and then each player in turn order orders them):
  outside this item's scope, noted for a follow-up.
- 603.3b's second part: the engine has no two-part placement; abilities triggering on another
  ability triggering (Historian's Boon) trigger as the first ability is put on the stack and go on
  the stack at the next placement, after a check. The stress board agrees; a difference would need
  a state-based action between the two parts.
- The priority holder is recorded but not compared (TestGame boards set it arbitrarily).

## Tests

`cargo test --workspace` passes (run with `MTG_SETTLE_SNAPSHOT` set, which records but changes
nothing; 64 test binaries, 0 failures), including `settle_diff::stress::tests::stress_boards_agree`,
the new engine test and the reference's 146 tests. `cargo build --workspace --all-targets` has no
new warnings. `mtg-tools interpretations --check` (300 entries, 77 provisional, 0 problems) and
`rulings-coverage --check` pass; `cr-coverage` 0 uncovered.

# nversion-replacement-1: a clean-room reference for replacement and prevention effects

Item: docs/agents/items/nversion-replacement-1.md. Result: `crates/mtg-replace-ref`, an
independent implementation of CR 614–616 written only from the CR text, the Scryfall
rulings and Oracle text, for nversion-replacement-2 to compare with `mtg-engine`.

## Clean room

The implementer and the reviewer read nothing under crates/mtg-engine, crates/mtg-layers-ref,
docs/interpretations, docs/agents/engine-gaps.md, or docs/agents reports/items about
replacement effects (other than this item's file). The crate depends only on serde and
serde_json (dev: mtg-data for the citation macros). One disclosure: while checking the
format of docs/agents/yield.tsv to add this item's row, the implementer saw its last three
rows, one of which summarizes gaps-fixes-6 (Land Equilibrium / Heart of Yavimaya rider
ordering). The reference and those card tests had already been written and passed; nothing
was changed because of it. The max-effort reviewer verified the dependencies, the diff
scope (only the crate plus the workspace members line and Cargo.lock), and that the Land
Equilibrium/Heart ordering code predates the peek (first commit 7945c81); verdict: clean.

## What it is

`run(&Input) -> Outcome` (or `run_json`, or the `mtg-replace-ref` binary on stdin/stdout).

- Input: a game snapshot (players: life, counters, library; objects: owner, controller, zone,
  token, characteristics, tapped, damage, counters, in combat, copy info), the effects that
  exist (`Effect`: source, controller, timestamp, origin static/self-only/resolved/
  self-replacement, a pattern of events it applies to, a condition, an action, uses for "the
  next time", a prevention shield), "can't" restrictions, and a list of steps of
  simultaneous events.
- Events: zone changes (cause, who puts it there, and for entering the battlefield: controller,
  tapped, counters, copy, back face up, cast, characteristics there, choices), damage (combat,
  preventable), life gain/loss/payment, counters put/removed, marked damage, draws, token
  creation, tap/untap, regeneration's parts, step/turn beginnings, win/lose; instructions that
  expand into events (mill, exile top N, look at top N put one in hand, sacrifice, discard,
  move chosen).
- Actions: change destination; replace with a sequence; before/after the event; "[cost]
  instead. If you do ... If you don't ..."; enters tapped/untapped, with counters, under your
  control, as a copy, back face up, with a choice, moving chosen objects (devour, Sutured
  Ghoul), with an optional cost (Breeding Pool); damage multiply/add/prevent (all, N per event,
  half rounded up, shield)/redirect; life floor (Worship); counter and token counts;
  regenerate; skip; skip-then.
- Output: the events that happened in order, grouped by simultaneity; every decision (chooser,
  kind, the rule giving it, options, what was chosen, whether the policy defaulted); every
  application of an effect with the 616.1 step it was chosen under; ignored (impossible)
  instructions; prevention records (615.13); scheduled skip-then actions; the state and
  effects afterwards.
- Decisions are returned, not asked: `Policy::FirstListed` or `Policy::Scripted(answers)`
  (by index or by value: `{"value": {"effect": 3}}`), so a harness can replay our engine's
  choices.

## Covers

CR 614.1–614.13 (kinds, timing, 614.5, 614.6, 614.7/7a, regeneration 614.8/701.19,
redirection 614.9, skips 614.10/10a/10b, draws 614.11/11a/121, enters 614.12/12a–c,
614.13a–c), 614.15, 614.16, 614.17/17c, all of 615 (615.1–615.13), 616.1, 616.1a–g, 616.2;
counters' replacement effects (122.1c, d, h), 119.7, 119.10, 120.3–120.4 damage results,
306.5b, 310.4b, 104.1.

Tests (119, `cargo test -p mtg-replace-ref`): every example of CR 614–616
(15 `cr_example!` citations: 614.4, 614.5, the three of 614.12, 614.13a, 614.13b, 614.13c,
615.4, 615.10, 615.11, both of 616.1f, 616.1g, 616.2), and the rulings of the item's cards that
are replacements or preventions (111 `ruling!` citations): Rest in Peace, Leyline of
the Void, Doubling Season, Hardened Scales, Furnace of Rath (incl. the Mending Hands order
example), Torbran, Fog, Circle of Protection: Red, Worship, Containment Priest, Spelunking,
Laboratory Maniac, Notion Thief, Underrealm Lich, Anafenza, Kalitas, Clone, Phyrexian
Metamorph, Heart of Yavimaya, Land Equilibrium, Lotus Vale, Mox Diamond, Sheltered Valley (no
rulings; behavior test), the five Words of, Pariah, Stuffy Doll, Gisela, Solemnity, Vizier of
Remedies, Melira; plus Essence of the Wild, Soul-Scar Mage, Breeding Pool. Skipped as the item
says (not replacements): Panharmonicon, Platinum Angel, Amulet of Vigor, Darkest Hour,
Hushwing Gryff, Boros Reckoner, Kor Firewalker; Worship checked: it is a replacement of the
life loss that is damage's result (120.4c), tested as such.

## Doesn't cover

614.11b/121.6c (additional action on a drawn card), 614.14 (linked exile abilities),
614.17a/b/d, replacement of the number of cards one instruction draws (121.2a), mana and
casting replacements, turning face up (614.1e), excess damage (120.4a), layers (the caller
gives characteristics), 101.4d APNAP restarts, teams, library positions (cards go on top),
shield counters' "as the result of an effect" (approximated by cause destroy).

The item names 616.3–616.5 and "614.16 (if you do)": this CR edition has only 616.1–616.2, and
614.16 is about tokens/counters from replacement effects; "if you do" is covered (reading 4).

## Readings (the crate README has them in full)

1. A one-use ("next time") effect applies to every event of one simultaneous step it matches,
   then is used up (615.8 says so for damage; extended to all).
2. Splitting a "prevent the next N" shield among simultaneous damage (615.7): the player picks
   how much to spend on each event, between what the rest can't absorb and all of it; first
   listed spends the most.
3. In a simultaneous step, events replaced by a sequence (Kalitas: exile, then a token) happen
   after the step's unreplaced/modified events, each sequence in APNAP order.
4. "If you do": a cost performed but replaced in part (discard exiled by Rest in Peace, life
   payment turned into exile by Ashiok) counts as done (so Breeding Pool paid through Ashiok
   enters untapped); a mandatory cost that can't be paid in full is paid as far as possible
   (609.3) and counts as not done (Lotus Vale with one untapped land loses it and goes to the
   graveyard); an optional cost that can't be paid in full can't be chosen (608.2d).
5. Counters that are the result of combat damage aren't put "by an effect" (Doubling Season
   doesn't double wither/infect combat counters); from noncombat damage they are.
6. Damage results aggregate per recipient (one life loss per player, one -1/-1 counter event
   per creature — Vizier's ruling) and lifelink per source.
7. "You" in a permanent's own "as enters" ability is the player it will enter under.
8. A permanent's static ability applies to the event moving it off the battlefield but not to
   permanents entering at the same time as it (rulings: Rest in Peace, Kalitas, Containment
   Priest, Vizier, Spelunking, Solemnity; CR Orb of Dreams).
9. A destruction redirected to exile (Rest in Peace) is still a destruction regeneration can
   replace.
10. The game ending (a player wins) stops everything after it.
11. Choices inside expansion instructions belong to the instructed player.

12. A cost paid while a permanent enters is seen by effects applied after it (Land
    Equilibrium's land count is taken after Heart of Yavimaya's Forest sacrifice).
13. "The first one they draw" counts only draws that happened (a replaced draw isn't it).

Debatable (a judge could go the other way): reading 3 (linearizing contradicts Thunder-Thrash
Elder's "sacrificed at the same time" ruling; fixing needs a restructure), 1 (extending "next
time" beyond damage), 4 (Lotus Vale), 5 (combat vs noncombat wither counters), 7 ("you" for a
card with no controller vs 109.5's owner), 12, 13, and shield counters protecting against
state-based destruction (122.1c says "as the result of an effect"; documented as not covered).

## Review

The review (max effort) found and fixed 12 defects in the reference, each with a test that
fails on the old code: unbounded recursion when a replacement turned one draw into N
(applied set not inherited by expansions; Thought Reflection); one-use effects used up while
doing nothing (615.12 unpreventable, 614.9 dead redirect); one-option choices recorded as
decisions; 614.12b life commitments never released; simultaneous instructions (each player
sacrifices) run one after another (Kalitas ruling); the life floor stopping damage below 1
(Fortune Thief, Sustaining Spirit, Angel's Grace rulings); stale events of moved objects still
replaced (614.7); omitted recipient filters matching nothing in JSON; overflow on huge JSON
amounts; entering permanents seen in their old zone by zone-qualified filters; Tatterkite's
own counter restriction as it enters; damage results processed a step too late (Ali from
Cairo ruling). It fixed 16 test errors (11 citations not exercised, Words of Wind modeled as
"creature" instead of "permanent", 4 tests that passed with their target logic broken) and
ran 48 mutations of engine.rs: 45 killed, 3 equivalent.

## What nversion-replacement-2 (the comparison harness) needs

- An extraction point in our engine: each event offered to `replace()` (or its equivalent)
  with the game snapshot the reference needs — players (life, counters, library order), the
  objects the event and the effects mention (owner, controller, zone, token, characteristics
  as they are now and, for entering permanents, as they would be on the battlefield; copy
  sources' copiable values), the active player and step, and cards drawn this step.
- A translation of our engine's active replacement/prevention effects and "can't" effects into
  the reference's `Effect`/`Restriction` (pattern + condition + action). This is the hard
  part: either per construct from our AST, or per card for a fixed corpus (the item's cards
  are a good first corpus, since the reference's tests already model them).
- Our engine's choices replayed as `Policy::Scripted` answers by value (effect ids, object ids,
  players, amounts), in the order the reference records decisions (APNAP of the choosing
  player, then the 616.1 loop; "as enters" choices as each effect applies; expansion choices
  when instructions happen), and a mapping of effect ids both ways.
- A comparison of the resulting event sequence (grouping into simultaneous steps, destination
  zones, amounts, enter status, counters), the decisions offered (options and choosers — a
  choice offered by one side and not the other is a finding), and the end state.
- Known places where a difference may be a reading rather than a bug: readings 1–11 above,
  ordering within a simultaneous step (reading 3), and ids (the reference keeps an object's id
  across zone changes; ours creates a new one, CR 400.7).
- Scenario sources: the reference's own 100+ tests' inputs (`Input` serializes to JSON), plus
  games from `mtg-sim --random-decks` filtered to events where two or more effects applied.

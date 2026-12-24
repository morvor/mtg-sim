# mtg-replace-compare — our replacement pipeline against the clean-room reference

Compares `mtg-engine`'s replacement and prevention pipeline (CR 614–616: `replacement.rs`,
`prevention.rs` and their callers) with `mtg-replace-ref`, a reference written from the
rules alone (its README has its model and its readings). Items: nversion-replacement-2
(report: `docs/agents/reports/nversion-replacement-2.md`), nversion-replacement-3
(`docs/agents/reports/nversion-replacement-3.md`: translation by shape, destructions,
copies, the corpus-biased random decks), nversion-replacement-4
(`docs/agents/reports/nversion-replacement-4.md`: conditions, entering costs, copy
exceptions, token copies, "can't" effects by kind, life and counters with the game
afterwards).

## How it works

1. **Extraction** (`mtg-engine/src/replace_log.rs`, opt-in): with `MTG_REPLACE_LOG=<dir>`
   set, or inside `replace_log::capture`, every event offered to `Game::replace` (and its
   variants) is logged as a `Record`: the game as the event is proposed (players' life,
   counters and library; every permanent and the objects the event and the effects name,
   with characteristics now and, for an entering permanent, as it would exist on the
   battlefield), the replacement, prevention and "can't" effects that exist, the event,
   each step of the pipeline (the effects of the class chosen among, CR 616.1a–e; the
   chooser; the pick; whether the player was asked; an optional effect declined), the
   decisions made, and the events that came out. Events replaced as one simultaneous zone
   change (`move_objects`) or one batch of damage (`deal_damage_batch`) share a `batch`;
   the events that follow from it in the same action (damage results, payments and
   sacrifices of "as enters" costs, a replacement's additional instructions) are its
   `followup`s, and an `after` record holds the game once they are done. Off, each hook is
   a thread-local flag check; nothing the engine does changes.
2. **Translation** (`translate.rs`, `ast.rs`, `corpus.rs`): a batch becomes one step of
   simultaneous events of the reference's `Input`; our snapshot becomes its `GameState` (the
   game as the batch's first event was proposed: `Group::objects`, since a permanent that
   instructions replacing one event of the batch put onto the battlefield is there already
   when our pipeline logs the next);
   the effects that exist are translated from the permanents' static abilities, the
   entering objects' own abilities (logged as they would exist on the battlefield, with
   the amount an "enters with X counters" would put), the effects by which the rules have a
   permanent enter with loyalty, defense or lore counters (CR 306.5b, 310.4b, 715.3a;
   logged with the candidates they are, `CandSnap::def`) and our resolved effects (shields,
   "this turn", "the next time"). `ast.rs` translates any of them by the shape of its
   definition (`ReplacementDef`): the event it watches (zone changes, entering, dying,
   draws, damage and noncombat damage, life gained and lost and lost to damage, counters,
   tokens, destructions, losing the game, steps beginning) with its object and player
   filters, and what it does (another destination, entering tapped, with counters, under
   your control, transformed, as a copy, "as enters" choices; prevention of all, of N, of
   a shield; multiplied, increased and decreased amounts, life gain and loss included;
   regeneration; life floors; instructions instead of the event or after it: draws, life,
   counters, tokens, exiling the top of a library, "your life total becomes N", moving
   everything a player owns in some zones). The parts one printed ability was compiled
   into are one effect (`Action::All`). Several instances of one ability of one object
   (modular 1 twice) are as many effects, but one option of ours, as nothing tells them
   apart (`compare::Instances`). "Can't" effects are translated the same way
   (`ast::restriction`: life, losing and winning, entering, sacrifice; "damage can't be
   prevented" is the damage event's own), and so are the effects shield and finality
   counters create (CR 122.1c, 122.1h) and Ashiok's custom effect on paying life.
   "Can't" effects about nothing the reference's events are (attacking, blocking,
   casting, activating, targeting, untapping, countering, playing lands: by the
   restriction's kind, `translate::NOT_ABOUT_EVENTS`) are left out, and so are "can't
   cause you to sacrifice" (Sigarda, Host of Herons: ours applies it before any event is
   proposed) when none of the group's effects makes a player sacrifice and none of its
   events is a sacrifice, and "can't enter
   the battlefield" (Grafdigger's Cage, CR 614.17d) when nothing in the group enters from
   the zones it names (nversion-replacement-4).
   Also added by nversion-replacement-4: a static ability with a condition ("as long as
   ...") is translated, as an effect without one, when it was logged as each of the
   group's events was proposed (our engine's statics are those whose condition holds) and
   none of them was replaced with instructions; an entering permanent's "as this enters,
   if [condition], ..." (kicker, escape, "unless you control ...") is given to the
   reference as the branch our log says the condition takes (`ReplSnap::cond`: the
   reference has no language for those conditions, so they're ours, not compared); "As ~
   enters, you may pay N life. If you don't, it enters tapped" is the reference's
   `EnterOptionalCost`; abilities a permanent gets as it enters ("and with trample") are
   left out (nothing the reference's events show); "choose odd or even", a card name or a
   number are choices (the last two as one placeholder: our engine asks them as decisions
   the replay doesn't match, and what's chosen changes nothing the events show); "you gain
   that much life plus N"; "sacrifice a [permanent]" instructions; the parts of a
   permanent's own "enter as a copy" ability our ability language marks as
   self-replacements (to apply them before the copy effect they complete: "if you do, it
   ...") are translated as the static abilities they are; "enter as a copy ..., except
   [exceptions]" is one copy effect with the card types the exceptions add (subtypes,
   supertypes, keywords and abilities added change nothing the events show; other
   exceptions aren't translated); a token copy of a permanent that enters after the event
   creating it has the copied permanent's "this permanent ..." effects (CR 614.12, 707.2);
   madness (CR 702.35a: a discard of the card is exiled instead).
   With the reference constructs a clean-room agent added for nversion-replacement-4
   (the reference's README, readings 14–21): "enter tapped as a copy" (Vesuva); copies of
   a card in a graveyard or in exile (Body Double, Echoing Deeps, the copy property tests'
   Dynamic Cloner: the log gives those cards, with their replacement abilities, when a
   permanent that may copy one enters); "can't enter the battlefield" (Grafdigger's Cage,
   the card as it is where it is; other 614.17d effects, as it would enter); who puts
   counters and "half that many, rounded down" (Vorinclex); "the next N damage ... is
   dealt to ... instead" (Harm's Way, Shining Shoal: our division of N among the
   recipients replayed for the reference's per-event amounts); "exile it with a void
   counter on it" (Dauthi Voidwalker; our engine's counters put on the card as it moves
   are part of the move, as the reference's `with_counters`); "non-[subtype]" (Grumgully);
   umbra armor's "remove all damage from it and destroy this Aura" (our nested
   destruction and the zone change it becomes are one event, as the reference's); reveal
   and behold entering costs.
   `corpus.rs` still translates, per card, the ~50 cards whose effects need more (costs
   and choices as a permanent enters, conditions). A group is skipped, with the reason
   counted, when our pipeline offered an effect neither translates (`logs --shapes`
   prints the shapes of those definitions, largest first), or the event is a keyword
   action our pipeline replaces as such.
   A destruction (`destroy`, lethal damage) is logged as a batch of its own, the zone
   changes it becomes following from it: the group compares the destruction's effects
   (regeneration, shield counters; "can't be regenerated" is logged with the event) and
   the zone change's ("dies", Rest in Peace) together with the reference's one zone
   change, and the game afterwards.
   A permanent our pipeline had enter that our engine then didn't put onto the battlefield
   because a "can't enter" effect stops it (CR 614.17d: ours checks after the pipeline;
   the permanent spell goes to its owner's graveyard, 608.3e) is compared as not entering
   when the reference stopped it too.
   A life gain, a life loss and counters put outside any batch are logged as batches of
   their own (`Game::gain_life`, `lose_life`, `add_counters`), with the game afterwards
   (nversion-replacement-4).
3. **Replay** (`compare.rs`): our players' choices (which effect to apply, optional
   effects, copy and "as enters" choices, objects chosen) are replayed by value as
   `Policy::Scripted`, each of the reference's decisions taking the first compatible
   choice of ours (rerun until stable). Ids: both sides talk about the objects as they
   were when the event was proposed (our ids); objects created afterwards (tokens) are
   compared without ids.
4. **Comparison**: the events that happened (zone changes with destination and enter
   status — tapped, counters, controller, copy, back face —, damage, life, counters,
   draws, tokens entering, game wins and losses) as multisets; the choices among effects
   (chooser and options; a choice offered by one side only is a finding); other decisions
   either side asked and the other didn't; life totals afterwards (so life paid); and
   every permanent there before and after that either side changed: tapped, damage
   marked and counters (so counters removed, by a shield counter's effect, and
   regeneration's tapping and removing of damage).
5. **Known readings**: a disagreement that comes from a reading registered in
   `docs/interpretations/replacement-prevention.md`, where the two sides knowingly read the
   rules differently, is labelled with the entry (`compare::registered_reading`:
   `dig-chosen-then-rest-separate-moves`,
   `replacing-instructions-run-as-the-effect-applies`,
   `life-floor-counts-life-gained-in-the-same-damage-event`,
   `damage-counters-put-by-different-players-are-separate-events` (no longer: the
   reference reads it the same since nversion-replacement-4, its reading 6); added by
   nversion-replacement-3: `entering-counter-modifiers-after-enters-with` (no longer:
   since research-settled-1 our engine orders the effects modifying how many counters are
   put among the "enters with" effects, as the reference does, and the label is gone),
   `land-played-this-way-enters-tapped-is-ordered` (no longer: since research-settled-1 such
   a land enters tapped in either order in ours too),
   `prevented-this-way-once-per-instance`; added by nversion-replacement-4: permanents
   entering together, some with a cost paid as they enter, which ours has enter at the same
   time and the reference's reading 3 one after another, and Kalitas's Zombie with the
   counter of a Grumgully dying in the same event, which the reference's reading 3 has
   enter once Grumgully is gone, `replacing-instructions-run-as-the-effect-applies`; each
   needs the effects of its reading, `LabelFacts`, since the review: an entering cost the
   reference applied, an "enters with" effect ours applied and the reference didn't whose
   source left the battlefield in the event; the label for a face-down card the reference's
   Grafdigger's Cage stops went with research-settled-2, which made ours stop it too;
   added by research-settled-1: the life gained as The Darkness Crystal exiles a creature
   instead of its dying, where ours still applies that creature's effect on it, a
   replacement effect (Plague Drone), `replacing-instructions-run-as-the-effect-applies`,
   or a "can't" effect (Rampaging Ferocidon),
   `cant-effects-exist-as-the-replaced-event-is-proposed`, and the reference's reading 3
   performs the sequence once it's gone; a cost paid instead of a permanent's entering
   (Lotus Vale) with an object that enters or leaves in the same event, which the
   reference offers and ours doesn't,
   `what-moves-with-an-entering-permanent-isnt-used-for-its-entering`;
   added by engine-fixes-dec23-2's review: permanents entering together whose own effects
   replaced their entering (two Lotus Vales, two Sheltered Valleys), which ours has enter at
   the same time, none of them sacrificed for another, and the reference's reading 3 one
   after another, `replaced-entry-is-the-entry-as-modified` (it needs two such permanents,
   `LabelFacts::replaced_entries`, and nothing but their moves to differ; or, since
   research-settled-1, one that enters, or goes elsewhere, with other objects in ours and
   apart from them in the reference, with nothing else to differ but when what's sacrificed
   for it moves and that the reference offers what entered before it for that));
   added by the review of research-settled-1's point 2: a permanent spell another player
   gained control of (`ObjSnap::taken`), which ours leaves with that player when Gather
   Specimens or its own text would have it enter under someone else's control, and the
   reference, which is told only who would control it, doesn't,
   `taken-spell-stays-with-its-taker`; the counter of an "enters with" effect whose source is
   sacrificed for the permanent's own "instead" (Heart of Yavimaya and a Grumgully that is a
   Forest), which ours applies before anything moves and the reference's reading 3 no longer
   finds, `entry-effects-of-a-leaving-source`; the choice among effects ours doesn't offer
   when one of them would repeat a process forever (Darksteel Colossus milled into Leyline of
   the Void, `StepSnap::no_return`), with Helm of Obedience
   `mill-until-exiles-what-could-return-forever`, with Grindstone
   `repeated-process-exiles-what-could-return-forever`;
   added by user-decisions-dec23-c: Lotus Vale or Scorched Ruins with one untapped land,
   which ours leaves alone and the reference's reading 4 sacrifices,
   `enter-sacrifice-instead-partial` (the same events but for the reference's sacrifices)),
   and the summary counts the disagreements "to triage" apart. A label needs the difference to have that
   reading's shape (the same events and totals with the life lost split per source; only
   the life lost to a player who gains life in the same event; a card put into a hand
   alone, then the rest; the same groups, ordered alike once the replacing sequences'
   one-exile and one-token groups are left out; one life gain of the whole amount against
   one per recipient), not just the card. (A destruction's
   effects before those on the zone change it is, `destruction-replacements-before-zone-change-replacements`,
   were labelled too until nversion-replacement-3's review found 616.1g decides it and
   fixed the reference, reading 9.) Each disagreement to
   triage is a finding: our bug, the reference's, or a new reading to register
   (`docs/agents/reports/nversion-replacement-2.md` has the triage of the first run).

   What the translation can't show: the snapshot gives the reference our count of the
   cards a player drew in their draw step, so reference reading 13 (an attempted draw from
   an empty library counts as "the first one they draw") never shows as a disagreement
   (register `first-draw-in-draw-step-is-a-card-drawn`); damage marked, counters removed,
   tapping and life paid are compared through the game afterwards, which only a batch has
   (since nversion-replacement-4 a life gain, a life loss and counters put outside any
   batch are batches of their own, so they have one too; a draw doesn't: the
   instructions a replacement leaves for after several draws run after all of them,
   CR 121.7); a prevention effect that
   follows a permanent spell to the permanent it becomes (CR 400.7c) names the spell's
   object, which the reference can't relate to the permanent; the reference offers a
   permanent that can't be sacrificed (Assault Suit) for a cost all the same, and counts it
   (Lotus Vale's two lands, CR 118.3), so a group with such a permanent and an effect that
   has a player sacrifice something is skipped (user-decisions-dec23-c); an "if you cast it"
   or "for each ... you control" of an entering permanent is logged as it is for the player
   it was going to enter under, so its entry is skipped if an effect has it enter under
   another player's control (Nine-Lives Familiar with Gather Specimens, CR 614.12;
   user-decisions-dec23-c).

## Sources

- `scenarios`: scenarios built with `TestGame` from real cards (`scenarios.rs`), mirroring
  the reference's own tests and its debatable readings.
- `logs <dir>`: records written by any process run with `MTG_REPLACE_LOG=<dir>`: our
  engine's tests (`MTG_REPLACE_LOG=$PWD/target/replog-tests cargo test -p mtg-engine`) and
  `mtg-sim` games (`MTG_REPLACE_LOG=$PWD/target/replog-sim cargo run --release -p mtg-sim --
  --random-decks --games 300`; `--min-applied 2` keeps the groups where two or more effects
  applied).
- Corpus-biased random decks: `mtg-replace-compare pool FILE` writes the fully supported
  cards with a replacement or prevention effect (2,316 at nversion-replacement-3), and
  `mtg-sim --random-decks --random-pool FILE` draws the random decks' spells from them
  only, so that random games put such cards together.
- A corpus deck (`decks/corpus.txt`): the corpus's cards and their enablers.

## Run

```sh
cargo run --release -p mtg-replace-compare -- scenarios [filter] [-v]
cargo run --release -p mtg-replace-compare -- logs target/replog-tests [-v] [--card NAME]
cargo run --release -p mtg-replace-compare -- logs target/replog-sim --min-applied 2
cargo run --release -p mtg-replace-compare -- logs target/replog-tests --shapes   # untranslated shapes
cargo run --release -p mtg-replace-compare -- logs target/replog-tests --card NAME --agreements   # what agreeing groups compared
cargo run --release -p mtg-replace-compare -- pool target/pool.txt
cargo run --release -p mtg-replace-compare -- dump <scenario>     # the raw records
scripts/replace_compare.sh [GAMES]   # all sources (also a corpus deck), counts only
```

`cargo test -p mtg-replace-compare` runs every scenario and fails on a disagreement that
isn't at a registered reading (seconds). The log-based sources are heavy (the engine's
whole test suite with the log on, ~1 hour on a 4-core machine, plus a few minutes of
`mtg-sim` games): run `scripts/replace_compare.sh` nightly or weekly and triage any
disagreement "to triage".

Each disagreement prints the findings, the effects each side applied, and with `-v` both
event lists and the reference's input as JSON (with the scripted policy), which reproduces
the reference's side: `echo '<input>' | cargo run -p mtg-replace-ref`.

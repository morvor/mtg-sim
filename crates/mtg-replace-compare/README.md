# mtg-replace-compare — our replacement pipeline against the clean-room reference

Compares `mtg-engine`'s replacement and prevention pipeline (CR 614–616: `replacement.rs`,
`prevention.rs` and their callers) with `mtg-replace-ref`, a reference written from the
rules alone (its README has its model and its readings). Items: nversion-replacement-2
(report: `docs/agents/reports/nversion-replacement-2.md`), nversion-replacement-3
(`docs/agents/reports/nversion-replacement-3.md`: translation by shape, destructions,
copies, the corpus-biased random decks), nversion-replacement-4
(`docs/agents/reports/nversion-replacement-4.md`: conditions, entering costs, copy
exceptions, token copies, "can't" effects by kind, life and counters with the game
afterwards), replace-ref-update (`docs/agents/reports/replace-ref-update.md`: one
simultaneous event compared as one step, what's done instead of part of it included).

## How it works

1. **Extraction** (`mtg-engine/src/replace_log.rs`, opt-in): with `MTG_REPLACE_LOG=<dir>`
   set, or inside `replace_log::capture`, every event offered to `Game::replace` (and its
   variants) is logged as a `Record`: the game as the event is proposed (players' life,
   counters and library; every permanent and the objects the event and the effects name,
   with characteristics now and, for an entering permanent, as it would exist on the
   battlefield; one that has left its zone, the source of an effect, is marked `gone`), the
   replacement, prevention and "can't" effects that exist, the event,
   each step of the pipeline (the effects of the class chosen among, CR 616.1a–e; the
   chooser; the pick; whether the player was asked, or had chosen before the event, as a
   resolving spell's controller may have; an optional effect declined), the effects that
   damage came too late for (`Record::too_late`), the
   decisions made, and the events that came out. (Not an event that no effect could apply
   to: none exists, and no permanent enters with it that might bring one.) Events replaced
   as one simultaneous zone change (`move_objects`) or one batch of damage
   (`deal_damage_batch`) share a `batch`;
   the events that follow from it in the same action (damage results, payments and
   sacrifices of "as enters" costs, a replacement's additional instructions) are its
   `followup`s, and an `after` record holds the game once they are done. What an effect has
   happen instead of one of the batch's events, or besides the exile it changes it into
   (Kalitas's Zombie), our engine does right after the others, and the log marks it
   `instead_of` that event's record: it's compared as one group of simultaneous events with
   them. Off, each hook is a thread-local flag check; nothing the engine does changes.
2. **Translation** (`translate.rs`, `ast.rs`, `corpus.rs`): a batch becomes one step of
   simultaneous events of the reference's `Input`; our snapshot becomes its `GameState` (the
   game as the batch's first event was proposed: `Group::objects`, since our engine may
   have carried out what replaces that event, as Lich's Mirror's shuffle, when it logs the
   next);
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
   exceptions aren't translated), and with the counters it has the copy enter with (Altered
   Ego; deep-review-dec25-2), one `all` in which the reference takes them to be the copy
   effect's (its reading 29): the step our pipeline gives them in is that effect's, and where
   they depend on what's copied (Spark Double, Moritte of the Frost, Dominion Saboteur,
   Undercover Operative) the group is skipped, since the reference's input has a fixed number
   and kind; "you may exile two creature cards from graveyards. If you do, it enters as a
   copy of one of those cards ..." (The Mimeoplasm) is the reference's
   `enter_as_copy_of_one_exiled`; a token copy of a permanent that enters after the event
   creating it has the copied permanent's "this permanent ..." effects (CR 614.12, 707.2);
   tokens entering together as copies of one card that isn't there (encore) have that card's,
   each given once for all of them (`translate::one_effect_for_all_copies`);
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
   prints the shapes of those definitions, largest first) or one of a permanent that
   entered or became a copy during the event (the second of two tokens, once the first has
   entered as Essence of the Wild: the reference has the game as the event was proposed),
   when the event is a keyword action our pipeline replaces as such, when damage is dealt
   as though its source had wither or infect (Everlasting Torment, Phyrexian Unlife: the
   reference goes by the source's keywords), or in a game in which teams share a
   life total (CR 810.9). Since user-decisions-dec23-d such a game's groups are compared if
   all they do is put counters and deal damage that changes no player's life (to creatures,
   or with infect), and no effect is about opponents (to the reference a teammate is one).
   An effect that existed, isn't translated and wasn't offered is left out, and the group is
   compared (or trivial): if our engine should have offered it, neither side shows that.
   Since the review of replace-ref-update the summary counts those groups and names the
   effects (each group with `MTG_REPLACE_COMPARE_DEBUG=1`). In the log of the engine's tests
   then, about 60
   compared groups and 2,300 trivial ones had one; where the effect was about the group's
   kind of event, the test was one of the effect's own card and checks that it doesn't
   apply.
   A copy of a spell or card is neither a card nor a token (CR 108.2, 707.10): the reference,
   which only tells tokens from the rest, is given it as a token with a subtype of its own that
   "a card or token" (Rest in Peace, Festival of Embers, Necrodominance, Hades) leaves out
   (`translate::card_or_token`; engine-fixes-dec25-1, before which a prepare spell's copy was
   exiled there).
   A destruction (`destroy`, lethal damage) is logged as a batch of its own, the zone
   changes it becomes following from it: the group compares the destruction's effects
   (regeneration, shield counters; "can't be regenerated" is logged with the event) and
   the zone change's ("dies", Rest in Peace) together with the reference's one zone
   change, and the game afterwards. The destructions and the losses of the game of a check
   of state-based actions are one batch, and its other zone changes (0 toughness, the
   legend rule, a commander's) join the step (CR 704.3), also when nothing is destroyed
   (since replace-ref-update). A loss replaced by moving everything its player owns
   (Lich's Mirror) is skipped when the check would also move something they own: its
   controller chooses (CR 400.6, the Mirror's ruling), and the reference has no such choice.
   So is a step in which an instruction moves, as its effect applies, what another event of
   the step moves ("instead sacrifice an enchantment", one that's being destroyed).
   The reference is told which permanents an effect gives their controller control of: they
   go back to their owner as that player loses and leaves the game, before the cards drawn
   instead of part of the step (CR 121.7, 800.4a; its reading 24).
   What enters as a copy of a permanent has the copied permanent's own "If this artifact
   would enter, ... instead" (Mox Diamond, Lotus Vale), also when that effect's own
   instruction puts the copy onto the battlefield.
   The game given to the reference is the one as the first event was proposed (since the
   review of replace-ref-update): a permanent that had left (`gone`) isn't on the
   battlefield, and a card an instruction of the step moved (one Lich's Mirror shuffled into
   its owner's library instead of a loss of the game) is that card where it was, not another
   one already in the library; both had hidden what our engine offers that isn't there. The
   cards of a library below the ten a snapshot has as objects are taken from the group's
   later records.
   A permanent our pipeline had enter that our engine then didn't put onto the battlefield
   because a "can't enter" effect stops it (CR 614.17d: ours checks after the pipeline;
   the permanent spell goes to its owner's graveyard, 608.3e) is compared as not entering
   when the reference stopped it too.
   A life gain, a life loss and counters put outside any batch are logged as batches of
   their own (`Game::gain_life`, `lose_life`, `add_counters`), with the game afterwards
   (nversion-replacement-4).
   Damage dealt at the same time (engine-fixes-dec24-2): the reference is told whether an
   effect applies once to all of it or once to each source's (its reading 32) by the effect's
   words, "would be dealt" or "would deal" (`ast::once_for`); a redirection that may be
   declined (Veteran Bodyguard has a condition too, which isn't translated) is its
   `may_redirect`. Life a player pays is logged as the life loss it is (CR 119.4), marked
   `paid` (`EvSnap::LoseLife`), and given to the reference as its `PayLife`; both sides'
   payments are compared as losses of life, the reference's whether an effect changed them
   (`LoseLife`, its reading 33) or not (`PayLife`).
   Since replace-ref-614-16:
   - Who puts counters and creates tokens (CR 614.16; the reference's reading 5): of the event
     as it was proposed, whether an effect puts the counters (of each player's part, when
     several put them: `CounterPart::by_effect`) or creates the tokens (not those of the cost of a
     spell or an activated ability; a cost a resolving ability asks for is part of its effect:
     Varchild's War-Riders); of the effects on them, whether their words are "if an effect would"
     (`effect_only`; ours has `ReplacementEvent::CreateTokensByEffect` for tokens). What another
     effect makes of that is each side's own to work out. Whether an effect puts or creates
     them in the first place is what our engine says: a mistake in that isn't found here, but
     by the engine's tests (`tests/cr/r614_016_*.rs`, `tests/rulings/counters_put_together.rs`).
     Before, "if an effect would put" on the counters of a cost, of damage or of a turn-based
     action was skipped.
   - "If your life total would be reduced to 0 or less, instead transform this creature and your
     life total becomes 3. Then if this creature didn't transform this way, you lose the game."
     (Enduring Angel) is the reference's `life_reduced`. The reference has no transforming: the
     translation says of a permanent that can't transform (`ObjSnap::can_transform`: a token, a
     single-faced copy) that its controller loses the game, and that one that can does turn over
     isn't compared. The losses an effect replaced together (`Record::losses_replaced`) are taken
     out of the other records of the event.
   - "If a source (a spell, a creature) would deal damage ..., prevent that damage and ..." is
     `prevent_each` (its reading 26; by the words, `ast::prevent_each`): The Mindskinner, with
     "each opponent mills that many cards", and Hostility, with a token for each 1 damage. "That
     many" is the damage, "prevented this way" what was prevented (its reading 28).
   - Milling: effects on how many cards a player mills (The Water Crystal, Bruvac) change the
     reference's `mill`, which it expands into the zone changes compared.
   - "A permanent your team controls" (Pir) is yours, in a game without shared life totals; in
     one with them the effect isn't translated.

   Still skipped, not being in the reference: transforming itself, shared life totals, another
   token added to those created (Peregrin Took's Food), a multiple or a part of the damage ("mill
   twice that many cards", Angel of Suffering; Sokrates, Athenian Teacher), and keyword actions
   other than milling. Skipped since its review, for tests that landed meanwhile: a copy of an
   Equipment with reconfigure put onto the battlefield attached (`EvSnap::Move::attached_to`; no
   creature then, CR 702.151b, which the reference isn't told), and the two cards of Thought
   Reflection's or Mr. Spock's effect that Alms Collector replaces: the log now has an effect on
   draws of several cards as a step when they're drawn while a draw is replaced
   (`replace_log::draws_replaced`), so that it's known to be untranslated. Nor are tokens
   created with counters compared when an effect applies to them (Littjara Mirrorlake, Ochre
   Jelly with Essence of the Wild: register `token-copys-counters-stay-under-a-later-copy-effect`):
   the reference's `create_tokens` has no counters.
3. **Replay** (`compare.rs`): our players' choices (which effect to apply, optional
   effects, copy and "as enters" choices, objects chosen) are replayed by value as
   `Policy::Scripted`, each of the reference's decisions taking the first compatible
   choice of ours (rerun until stable). Ids: both sides talk about the objects as they
   were when the event was proposed (our ids); objects created afterwards (tokens) are
   compared without ids.
4. **Comparison**: the events that happened (zone changes with destination and enter
   status — tapped, counters, controller, copy, back face —, damage, life, counters,
   draws, tokens entering, game wins and losses) as multisets, one source's damage to one
   recipient added up (redirected there from several recipients, it's still in parts in the
   reference); the choices among effects
   (chooser and options; a choice offered by one side only is a finding); other decisions
   either side asked and the other didn't, and the objects a choice of objects offered
   (what to copy, sacrifice or discard; since the review of replace-ref-update); life
   totals afterwards; and
   every permanent there before and after that either side changed: tapped, damage
   marked and counters (so counters removed, by a shield counter's effect, and
   regeneration's tapping and removing of damage). Of damage dealt at the same time, also an
   effect ours applied to some of it, without asking, before one its player had chosen over it
   (`compare::against_the_choice`): which of two comes first is one choice in ours, for all the
   damage both apply to, and the reference's player, who may choose for that part alone (its
   reading 32), can come to the same, which would pass for that registered reading. (A
   replacement effect applied to the damage, or to other damage to this recipient, before a
   redirection had it dealt to this recipient has had its one opportunity, CR 614.5, and isn't
   passed over.)
5. **Known readings**: a disagreement that comes from a reading registered in
   `docs/interpretations/replacement-prevention.md`, where the two sides knowingly read the
   rules differently, is labelled with the entry (`compare::registered_reading`:
   `dig-chosen-then-rest-separate-moves` (no longer: ours moves them together too since
   research-settled-1),
   `replacing-instructions-run-as-the-effect-applies`,
   `life-floor-counts-life-gained-in-the-same-damage-event` (no longer: the reference
   reads it the same since replace-ref-update, its reading 23),
   `damage-counters-put-by-different-players-are-separate-events` (no longer: they're one
   event with a part for each player on both sides since user-decisions-dec23-d,
   `damage-counters-put-by-different-players-one-event`, the reference's reading 6); added by
   nversion-replacement-3: `entering-counter-modifiers-after-enters-with` (no longer:
   since research-settled-1 our engine orders the effects modifying how many counters are
   put among the "enters with" effects, as the reference does, and the label is gone),
   `land-played-this-way-enters-tapped-is-ordered` (no longer: since research-settled-1 such
   a land enters tapped in either order in ours too),
   `prevented-this-way-once-per-instance` (no longer: the reference reads it the same since
   replace-ref-update, its reading 26); added by replace-ref-update:
   `entries-worked-out-before-anything-moves` (no longer: since engine-fixes-dec24-1 our
   engine counts the Forest that will be sacrificed for Heart of Yavimaya for Land
   Equilibrium too, as the reference's reading 12 does); added by the review of research-settled-1's point 2: a permanent
   spell another player gained control of (`ObjSnap::taken`), which ours leaves with that
   player when Gather Specimens or its own text would have it enter under someone else's
   control, and the reference, which is told only who would control it, doesn't,
   `taken-spell-stays-with-its-taker`; the choice among effects ours doesn't offer when one of
   them would repeat a process forever (Darksteel Colossus milled into Leyline of the Void,
   `StepSnap::no_return`), with Helm of Obedience
   `mill-until-exiles-what-could-return-forever`, with Grindstone
   `repeated-process-exiles-what-could-return-forever`; added by engine-fixes-dec24-2: a
   prevention of "the next N damage" to a creature that Palisade Giant's effect would redirect
   more to waiting for that in ours, if its controller chooses so, and any effect on the damage
   to a creature that Warrior en-Kor's would have some of its own dealt to, which the reference
   doesn't offer (`compare::waits_for_more`; the choice itself isn't compared), what several
   activations of Warrior en-Kor's ability redirect of one source's damage being one event in
   ours (`compare::joined_lots`), a choice between a redirection that other damage waits for and
   another effect on the damage it's about (Mending Hands and Pariah, with Phytohydra's effect
   waiting for Pariah's; there the redirection comes with the choice that it's waited for,
   `compare::ordered_what_was_waited_for`), since deep-review-dec30 a replacement effect used
   before a redirection that brings more damage (Phytohydra's before Pariah's on it), which
   ours doesn't apply to that damage (614.5; the log says so, `Record::too_late`) and the
   reference does or offers (`compare::used_before_more_came`; whether the redirection comes
   first isn't compared where the reference has nothing to ask, as each effect is applied to
   what comes too with the same result, `compare::applies_to_what_comes`), and the same players choosing among the same effects in other
   questions (what ours asked once is answered alike for each source's damage the reference asks
   about, `compare::answers_for`), or with choices of theirs in the reference that come to what
   ours came to (of those, ones that leave the game as ours was afterwards come first, then ones
   among the same effects; `compare::among_the_same`, `compare::another_outcome`),
   `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`),
   and the summary counts the disagreements "to triage" apart. A label needs the difference to have that reading's shape (a card put into
   a hand alone, then the rest, by one replacing effect; consecutive
   groups of ours that make up one group of the reference, each before the last the whole of
   what an instruction does instead of a loss of the game (Lich's Mirror's shuffle), which
   our engine does as the effect applies and the log nests in the record of the event
   replaced, moves to one zone; what's done instead of any other event has to be one group
   with the step in both, since the review of replace-ref-update; ours offering each choice
   the reference does but for the effects that would put the card back into its library, and
   no other; the spell entering in ours under the control of the player who took it), not just
   the card.
   Labels that are gone, so that a difference there is a finding: a destruction's effects
   before those on the zone change it is
   (`destruction-replacements-before-zone-change-replacements`), since nversion-replacement-3's
   review found 616.1g decides it and fixed the reference, reading 9; a face-down card the
   reference's Grafdigger's Cage stopped and ours let enter, since research-settled-2 had ours
   stop it too (`face-down-entry-checked-in-the-zone-it-leaves`); and, since
   replace-ref-update made the reference's reading 3 one simultaneous step that all the
   effects that existed before it apply to, those for what it had performed one after
   another: permanents entering with one that paid a cost, Kalitas's Zombie with a dying
   Grumgully's counter and The Darkness Crystal's life for a dying Plague Drone
   (`replacing-instructions-run-as-the-effect-applies`), or for a dying Rampaging Ferocidon
   (`cant-effects-exist-as-the-replaced-event-is-proposed`), permanents entering together
   whose own effects replaced their entering (two Lotus Vales, two Sheltered Valleys;
   `replaced-entry-is-the-entry-as-modified`), one with the counter of what's sacrificed for
   it (Heart of Yavimaya and a Grumgully that is a Forest,
   `entry-effects-of-a-leaving-source`), and one of them paid for with what enters or
   leaves in the same event (`what-moves-with-an-entering-permanent-isnt-used-for-its-entering`);
   the life gained for the damage a one-use effect prevents to several recipients at the
   same time (Awe Strike on a trampler, `prevented-this-way-once-per-instance`); and Lotus
   Vale or Scorched Ruins with one untapped land, which the reference's reading 4 leaves alone
   too since diff-triage-3 (`enter-sacrifice-instead-partial`).
   Each disagreement to triage is a finding: our bug, the reference's, or a new reading to
   register (`docs/agents/reports/nversion-replacement-2.md` has the triage of the first
   run).

   What the translation can't show: the snapshot gives the reference our count of the
   cards a player drew in their draw step, so how the reference counts "the first one they
   draw" itself (its reading 13; the same as ours since replace-ref-update, register
   `first-draw-in-draw-step-is-a-card-drawn`) is never compared; damage marked, counters removed
   and tapping are compared through the game afterwards, which only a batch has
   (since nversion-replacement-4 a life gain, a life loss and counters put outside any
   batch are batches of their own, so they have one too; a draw doesn't: the
   instructions a replacement leaves for after several draws run after all of them,
   CR 121.7); a prevention effect that
   follows a permanent spell to the permanent it becomes (CR 400.7c) names the spell's
   object, which the reference can't relate to the permanent; an "if you cast it"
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
  applied). A test that creates thousands of tokens at once turns the log off
  (`replace_log::off`): it would have a record of each with the whole board in it, which takes
  far too long.
- Corpus-biased random decks: `mtg-replace-compare pool FILE` writes the fully supported
  cards with a replacement or prevention effect (2,316 at nversion-replacement-3), and
  `mtg-sim --random-decks --random-pool FILE` draws the random decks' spells from them
  only, so that random games put such cards together.
- A corpus deck (`decks/corpus.txt`): the corpus's cards and their enablers.
- `damage <from> <count>` (`damage.rs`): boards at random with a few of the permanents with an
  effect on damage (since replace-ref-614-16 with Enduring Angel, its controller at a low life
  total, and with +1/+1 counters on the creatures whose effect is about them, one of which is
  added to every fourth board or so), shield counters, shields and redirections by spells, and one
  batch of damage; more of them put effects together in a minute than thousands of games do. The
  players choose at random (a difference on a board where a shield was divided among several recipients is at the
  reading `shield-divided-among-recipients`: ours asks for it before anything else); with
  `--all-choices` what the damage can come to by any of their choices is compared with what it can
  in the reference, but for what dividing a shield between two sources comes to (ours has a player
  put them in order); five kinds of boards it reports are known: with a replacement effect that
  damage came too late for (614.5, above), with two redirections that bring one recipient damage,
  at once or the second what the first brought elsewhere (docs/agents/engine-gaps.md), with two
  activations of Warrior en-Kor's ability (one event in ours, `compare::joined_lots`), with one
  source's damage to one recipient of which only a part was doubled before the rest was dealt
  there instead (an effect that adds 2, or halves, applies to each part in ours, CR 614.5, and
  once to both there), and with permanents that are dealt damage themselves and have others' dealt
  to them (Palisade Giant and Ancient Adamantoise, or Vigor): the reference asks what's done first
  with the damage of the first event, so an effect only on that of another one can't be chosen to
  come before. `--orders` leaves the reference out and gives the same damage in two other orders:
  by its players' choices it has to come to the same. A difference on a board with a shield for
  several recipients (Harm's Way) is counted on its own, and shown with `-v`: its player divides it
  too early (docs/agents/engine-gaps.md, for both).

## Run

```sh
cargo run --release -p mtg-replace-compare -- scenarios [filter] [-v]
cargo run --release -p mtg-replace-compare -- logs target/replog-tests [-v] [--card NAME]
cargo run --release -p mtg-replace-compare -- logs target/replog-sim --min-applied 2
cargo run --release -p mtg-replace-compare -- logs target/replog-tests --shapes   # untranslated shapes
cargo run --release -p mtg-replace-compare -- logs target/replog-tests --card NAME --agreements   # what agreeing groups compared
cargo run --release -p mtg-replace-compare -- damage 0 20000 [--orders | --all-choices] [--only FILE] [--show N] [-v]   # FILE: card names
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

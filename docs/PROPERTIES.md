# Metamorphic properties

Tests that check one situation at a time can share the implementer's misunderstanding.
The properties here relate two runs of a whole game that must agree, so they catch whole
classes of bugs on every card without anyone predicting outcomes. (The in-game invariants
of the every-card fuzz — no state-based action pending at priority, consistent zones,
damage, pools, life and counter accounting — are in `crates/mtg-sim/src/checks.rs`.)

Properties 1–4 relate whole random games. Properties 5–8 are checked exhaustively: over
every fully supported card, or over many small generated cases against a brute-force
oracle written from the rules (not from the engine code it checks). Properties 9–14
(property-tests-3) look at what those don't: the list of legal actions, the layers' independence
from order, copies of abilities and spells as they resolve, the multiplayer variants, the
library cards a decision shows, and payments with cost changes.

Code: `crates/mtg-engine/src/properties/` (the checks, a seat-independent agent, the
canonical renaming of players and objects; `copies.rs`, `copies_resolved.rs`, `payment.rs`,
`damage.rs`, `layer_order.rs`),
`crates/mtg-api/src/replay.rs` (transcripts and replays), `crates/mtg-api/src/hidden.rs`
(hidden information), `shown.rs` (the cards shown), `exact.rs` (legal actions). Tests: `crates/mtg-engine/tests/properties/` (a fixed set of games,
and samples of properties 5, 7 and 8), `crates/mtg-api/tests/replay.rs`,
`crates/mtg-api/tests/hidden_information.rs`. `mtg-sim --properties --property NAME` runs
each property at scale (`crates/mtg-sim/src/properties.rs`, `exhaustive.rs`).

## Running

```sh
cargo test -p mtg-engine --test properties        # the fixed set (2, 3 and 4 players)
cargo test -p mtg-api --test replay               # protocol replays
cargo run --release -p mtg-sim -- --properties --games 2000 --jobs 3
cargo run --release -p mtg-sim -- --properties --property seat --games 500 --seed 7
```

`--property` is `seat`, `snapshot`, `rollback`, `determinism`, `replay` or `all` (the
default; repeatable) for properties 1–4; properties 5–8 have their own runner:

```sh
cargo run --release -p mtg-sim -- --properties --property copies --jobs 3           # every card (about a minute)
cargo run --release -p mtg-sim -- --properties --property copies --card "Clone"     # one card
cargo run --release -p mtg-sim -- --properties --property copies-dynamic --stride 1 --jobs 3
cargo run --release -p mtg-sim -- --properties --property hidden --games 400 --jobs 3
cargo run --release -p mtg-sim -- --properties --property payment --games 200000 --jobs 3
cargo run --release -p mtg-sim -- --properties --property damage --games 20000 --jobs 3
cargo run --release -p mtg-sim -- --properties --property copies-resolved --jobs 3   # 11: every card
cargo run --release -p mtg-sim -- --properties --property actions --games 500 --jobs 3   # 9 and 10
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 0 --count 4000 --exact 10   # 9 and 10
cargo run --release -p mtg-sim -- --properties --kind 2hg --games 300 --jobs 3   # 12: range, 2hg, emperor, grand-melee
```

Property 13 is part of `hidden`, and 14 of `payment`. `--kind` plays properties 1–4 (with
`--property`, one of them) in games of that variant.

`copies` takes `--from N --count M` (cards of the pool sorted by name) or `--card NAME`;
`copies-dynamic` checks every `--stride`th card (default 100) from `--from`; `hidden`, `actions`,
`payment` and `damage` check `--games` cases from `--seed` (`--only G` replays case G). With
`--random-pool FILE` the random decks of `hidden` and `actions` are drawn from the cards FILE names
(one per line), so that cards about the same rules meet more often.
Each violation is printed with the command that reproduces it. `MTG_COPY_DEBUG=1` prints
both games' outcomes and logs for a dynamic copy check (`--card NAME`),
`MTG_DAMAGE_DEBUG=1` every assignment a combat damage case compares, and `MTG_EXACT_BOARD=1`
the board at each violation of property 9.

For properties 1–4: Games get new random decks (`mtg-sim`'s random 60-card decks of fully
supported cards) and cycle through 2, 2, 3 and 4 players unless `--players N` is given; they
end in a draw after `--max-turns` (40) turns or 4,000 decisions. A violation or a panic is
printed with the command that reproduces it (`--only G`), and the run exits with status 1.
For a difference in the hash of a whole game, the report shows the first differing text;
`MTG_PROPERTY_CONTEXT=N` widens the context shown around it.

The agents (`properties::PropertyAgent`) play at random, a little like `RandomAgent`, but
they choose among options sorted by canonical keys, so they make the same choices in games
that differ only in seats; they take a mulligan now and then, and at priority they
sometimes try an action that isn't legal (see property 3). Every decision is recorded:
who made it, the decision with its options in canonical order, and the answer; at every
priority decision also the canonical state (turn, step, priority, each player's life,
counters, zones, mana pool, and every object on the battlefield, on the stack, in exile and
in the command zone with its status, counters, damage, timestamp and characteristics).

Coverage-guided fuzzing (`crates/mtg-fuzz`, its README) checks properties 1–4 per game too:
its `game` target drives the same agents from the fuzzer's bytes (`GameSetup::choice_bytes`)
with malformed answers mixed in (`GameSetup::invalid_rate`, which the engine must replace with
its defaults), and checks rollback identity, determinism, a snapshot or seat symmetry,
whichever the input's header picks.

## 1. Seat symmetry

**Rules basis.** CR 101.4 (APNAP order: the active player, then the others in turn order),
102.1, 103.1 (turn order begins with the starting player), 500.1, 613.7m (simultaneous
timestamps in APNAP order). Nothing in the rules depends on a player's seat number, only on
turn order and the players' choices.

**The property.** Two games differ only in which seat each deck sits in: deck *i* sits in
seat *(i + r) mod n* (a rotation, so turn order is unchanged), and deck 0 goes first. With
`GameConfig::player_rng_keys` each player's randomness (library shuffles, random discards,
random cards revealed from a hand) comes from their own stream keyed by their deck, not
their seat, so each library starts in the same order in both games. The two games must be
identical up to renaming the players and objects: their transcripts are equal.

**Renaming** (`properties::Canon`). A player is named by their deck. Objects are numbered in
creation order; the cards a game starts with are renumbered by their owner's deck, and
objects created later keep their ids, which agree between two games that stay alike.
Ability ids are named by their place among their object's abilities. Lists whose order
the rules don't give (option lists, the attackers in combat) are sorted.

**Scope.** The fuzz mode checks one rotation per random game (2, 3 and 4 players); the
tests check every rotation of a fixed set of 2- and 3-player games and one of a 4-player
game.

## 2. Snapshot equivalence

**The property.** The engine reverses illegal actions by restoring a clone of the whole
`Game` (`Game::roll_back`, which then keeps CR 734.1's library actions). At a random point
of a random game (after `seed mod 1200` units of play), the game and its agents are cloned; the original and the copy are played
to the end with identical agents, and their transcripts after the copy, a hash of the
whole game's debug output at the beginning of every turn, and the final game must be
equal. A difference means state a clone doesn't copy faithfully or shares with the
original (shared mutable state behind `Rc`/`Arc`, registries, caches, per-action
trackers).

## 3. Rollback identity

**Rules basis.** CR 734.1: if a player starts an action that can't legally be completed,
the entire action is reversed and payments are canceled; no abilities trigger and no
effects apply as a result. CR 734.2: the player who had priority retains it.

**The property.** Whenever the engine reverses an action a player began at priority
(casting a spell, activating an ability, playing a land, a special action), the game when
that player is next asked equals the game when they chose the action. The agents try
actions that aren't legal (at least one priority decision in five): casting any card in any
hand, activating any activated ability of any permanent, playing any land card in their
hand.

**What may differ.** CR 734.1 lets these stay: moving cards to a library, moving cards from
a library to a zone other than the stack, shuffling a library, revealing cards from a
library. The engine keeps them: it restores the game from before the action, then performs
those library actions again (`reversal::keep_library_actions`, register entry
`illegal-action-reversal-restores-libraries`), and with them the whole of each mana ability
that did one (`kept_mana_abilities.rs`, `reversal-undoes-mana-abilities`), and abilities may
trigger on them
(`reversal-kept-library-actions-trigger`). So the property is "exactly, except the library
actions 734.1 keeps": a reversal that kept none (`Game::reversals` counts the kept ones)
must leave the game exactly as it was; one that kept some is checked for what it must
still undo (`properties::agent::undone_difference`): each player's life total, counters and
mana pool, each permanent still on the battlefield as it was (tapped, counters, damage,
controller), and the stack, to which only triggered abilities may have been added. When a
whole mana ability was kept (its cost paid, its mana in the pool), what it changed must be
accounted for by what happened since the reversal: life totals by the life gained and lost,
the pools by the mana such abilities made and cost, a changed permanent or player's counters
by an event about it. The command line reports how many reversals kept library actions
(few in games of random decks); the tests also play decks full of mana abilities that do
something to a library, trying an action that isn't legal at half of the priority decisions
(`mana_abilities_that_stay` in `tests/properties/rollback.rs`).
Besides, the comparison ignores the simulation's bookkeeping, which isn't game state: the
decision counter, the count of reversed attempts at this priority, the log, the count of
state-based-action checks, the events recorded for observers (whose positions don't go back
on a reversal, `EventFeed::skip_to`), the counts of kept library actions and mana abilities,
and the loop watch (CR 733.3, 104.4b), which records the choices players made at priority,
attempts included.

## 4. Determinism and replay

**The property.** The same seed and the same decisions give the same game:

* `determinism`: the same game played twice in one process gives equal transcripts, equal
  hashes of the whole game at the beginning of every turn, and an equal final game.
  (Two builds aren't compared: the registries the engine lists things from are ordered by
  name, not as the linker placed them.)
* `replay`: a game played through the agent protocol (an `mtg_api::Session` with every seat
  external, answered at random) is recorded as a transcript in the `--transcript` format;
  replayed in a new game from the transcript's answers (`mtg_api::replay`), every request
  and each seat's game-over message must equal the recorded one. The tests also replay a
  game played by child processes (`ExternalAgent`, `examples/random_client.py`) from its
  transcript file, and check that a different game is noticed. On the command line,
  `mtg-sim --agent 1=replay:FILE` replays a seat from a transcript written by
  `--transcript FILE` (with the same seed and decks), reporting any difference.

**Ability ids.** Ability ids come from a counter shared by the whole process, and many
abilities are created as a game goes (a delayed trigger's ability as it triggers, a Clue's
ability as a player investigates, abilities acquired from other objects), so two runs of
the same game in one process, or a run and its replay, number them differently. They are
compared up to a consistent renaming, like objects: in debug output by order of first
appearance (`properties::agent::rename_uids`), in requests by pairing the ids as they are
met (`replay::AbilityRenaming`).

## 5. Copies have the original's copiable values

**Rules basis.** CR 707.2 (a copy acquires the copiable values: name, mana cost, color
indicator, types, rules text, power, toughness, loyalty — and defense — as modified by
other copy effects, face-down status and "as ... enters" abilities that set them), 707.3,
707.4 (becoming a copy), 707.5 (entering as a copy: its own "as this enters" abilities
apply), 707.7 (linked abilities stay linked on the copy), 707.8–707.8a (double-faced
permanents: the face that's up; a token copy is double-faced with the same face up),
707.9 (exceptions, which are copiable values of the copy: 707.9b), 707.10 (a copy of a
spell: its characteristics and every choice made for it), 707.10f (a copy of a permanent
spell becomes a token).

**The static check** (`properties::copies::check_card`), for every fully supported card
(the pool `mtg-sim --every-card` uses: real paper playable cards, one per name; 33,092 at
the latest run).
For a permanent card, with each face that can be up (the front, the back of a
double-faced card, a flip card flipped):

* the card put onto the battlefield directly, and entered through a real zone change,
  has the printed copiable values (unless an ability of its sets them as it enters);
* a token created as a copy of it (under the opponent's control, so the original's
  abilities about its controller's tokens don't apply; with the back face up for a
  double-faced card, CR 707.8a), a vanilla creature that becomes a copy of it, and a
  permanent that enters as a copy of it (Clone, Sculpting Steel, Copy Enchantment or Vesuva,
  whichever can copy what the original is now) have the original's copiable values, as
  modified by the copy's status (CR 707.3, 110.5b): the copy is unflipped, so a copy of a
  flipped flip card has the card's normal characteristics;
* a token copy of it with exceptions (`properties::copies_of_copies`; "except it's 1/1", and
  "except its name is Someone Else, and it's a 4/4 green Spirit creature with flying in
  addition to its other types") has the printed values as those exceptions change them, worked
  out without the engine — a face that isn't a creature gets no power and toughness (the
  rulings of Mindlink Mech and Quicksilver Gargantuan) — and a token copy of that token, and
  for a flip card or a Room a creature that becomes a copy of it, have what that token has
  (CR 707.3); and so it is again once each is turned over: the double-faced token transforms,
  the flip card flips, both doors of the Room are unlocked (CR 707.8a, 709.5, 710.1c);
* cast with plenty of mana on a board with something to target, a copy of the spell
  (`copy::copy_spell`) has the spell's copiable values and every choice — modes and
  targets, X, times kicked, costs paid, the casting method, the objects that paid its
  costs, chosen values and choices — and is a spell copy its controller owns (CR 707.10);
  a copy of a permanent spell resolves as a token with the card's copiable values.

Copiable values are compared field by field: name, mana cost, color indicator, colors,
supertypes, card types, subtypes, "every creature type", power, toughness, loyalty, defense,
the card the values come from (its other faces and halves, CR 709.5b, 716.2b), and the
abilities by their structural fingerprints (`structure::fingerprint`), in order — with
which abilities share a link compared as a partition, since a copy's links are its own.

**Allowed differences.** A token copy is a token. A copy effect's own exceptions (CR
707.9): the cards used here have none, except in the check of exceptions, whose expected values
leave out the abilities, the color indicator and the card the values come from (those are
compared from the first copy on). A copy that may itself enter as a copy of
something (a token copy of a Clone) doesn't. A copy of a card whose "as this enters"
ability sets characteristics ("it becomes your choice of a 3/3 creature with flying,
...") makes its own choice as it enters, on top of the copied values ("there will be two
copy effects", Corrupted Shapeshifter's rulings; CR 707.2): for those cards the power,
toughness, abilities, types, subtypes and colors aren't compared. Cards that can't be
copied this way in the fixture are counted (714: spells that can't be cast there, Auras
with nothing they could enchant).

**The dynamic check** (`properties::copies::check_dynamic`): the same script with the
card and with a copy of it must give the same outcome. The copy is a card entering as a
copy of the card (a custom Clone for any permanent), or for a double-faced card a token
copy (only double-faced permanents transform, CR 701.27d). The script: it enters (its
triggered abilities resolve with the default choices), each of its first four activated
abilities is activated with plenty of mana and resolves, it attacks if it's a creature,
and the game goes on to its controller's next turn. After each step the two games'
outcomes are compared: each player's life, counters, hand, library and graveyard sizes,
the names in graveyards and exile, mana pools; every permanent's name, controller,
status, counters, power and toughness, damage and attachment; the stack. Once the card
leaves the battlefield in both games the comparison stops (the copy was a different card,
or a token, from then on); if it leaves in only one, that's a difference.

**Scope.** `cargo test` checks every 20th card of the pool statically (1,658 cards, 14,837
copies, under a minute in a debug build) and the dynamic check on every 300th (104 cards);
`mtg-sim` checks the whole pool, both ways.

## 6. Hidden information stays hidden

**Rules basis.** CR 400.2 (libraries and hands are hidden zones), 401.2 (library order),
402.3 (a player may look at only their own hand), 406.3 (face-down exiled cards), 708.5
(face-down spells and permanents), 103.3a and 718.2 (face-down supplementary decks),
702.106a (hidden agenda); the visibility rules of `mtg_api::visibility`.

**The property.** What a player is shown — the observation, every legal option of the
decision with its description, and the events since their previous decision, as the JSON
request of `docs/AGENT_PROTOCOL.md` — doesn't depend on information hidden from them.

**The check** (`mtg_api::hidden::check_game`). A random game is played with random
agents. At each decision that isn't a priority decision, and every 4th priority decision
(3rd in the tests), a copy of the game is made that differs only in what the deciding
player can't see, and the request is prepared for that player in both; the two must be
identical, object ids included:

* another player's hand: the identities of hidden hand cards are exchanged with those of
  hidden library cards (the hand keeps its size, each object its id);
* the order of every library, the player's own too: the hidden cards change places, each
  keeping its id;
* the identity of a face-down card the player can't look at (a face-down permanent or
  spell, a card exiled face down): exchanged with that of a hidden library card of the
  same owner; and which card is where in a face-down deck in the command zone
  (Attraction, planar, scheme; their objects are numbered in their order once shuffled,
  so the cards are exchanged, not the objects).

Only objects hidden from the player since they were put into their zone are changed (not
a card returned to a hand from a graveyard, nor one revealed since: the event feed holds
the reveals), and the cards a decision shows from a library (a search) are left alone.

**Ids** (`check_start`): two games whose decks hold the same cards in different orders
(each library then holds them in another order, and the objects get their ids in the
deck's order) must look the same to each player at their first decision once the opening
hands are drawn. Before that, the decks are in the order they were given, which nobody
sees but which ids follow; the comparison starts after the shuffle.

**Scope.** The tests play two games of decks full of secrets (morphs, manifests, cloaks,
disguises, foretell, hands looked at and revealed, library searches; 2 players) and two
random games (2 and 3 players), and check ids at the start with random decks and with
Attraction, planar and scheme decks and hidden agenda conspiracies; `mtg-sim` plays
random games of 2, 2, 3 and 4 players.

## 7. Mana payment

**Rules basis.** CR 601.2g–h (mana abilities are activated, then the total cost is paid),
605.3a, 106.6 (spending restrictions), 107.4 (mana symbols: hybrid, monocolored hybrid,
Phyrexian, snow, X, generic and colorless), 107.4f (2 life for a Phyrexian symbol), 118.3,
119.4 (paying life only with that much life).

**The check** (`properties::payment::check`). A random board: up to five sources among
basic, snow, dual and pain lands, City of Brass, Llanowar Elves, Birds of Paradise,
Treasures, Sol Ring, and sources with spending restrictions (Ancient Ziggurat: creature
spells; Pillar of the Paruns: multicolored spells; Mishra's Workshop: artifact spells);
sometimes mana already in the pool; life 1, 2, 3, 4 or 20. A spell with one to four
random symbols (colored, colorless, generic, hybrid, monocolored hybrid, Phyrexian, snow,
X with a value of 0–2), a creature, artifact or sorcery. The oracle models each source by
hand from its Oracle text (what each of its mana abilities adds, the damage it deals, the
restriction on its mana) and searches every way of activating them (each at most once,
each choice of color) and every assignment of the mana to the symbols, with life for
Phyrexian symbols — only life left after the mana abilities' damage.

* Whenever the oracle finds a payment, the spell must be a legal action, the values offered
  for its X must reach the one paid for, and casting it must succeed, with that X and with
  every choice left to its default.
* Every payment the engine makes must be legal: some activation of the sources it used
  must make exactly the mana spent plus what's left in the pool, and the mana spent (with
  its snow status and restrictions) and the life it lost beyond the sources' damage must
  pay the cost.

**Scope.** 300 boards in `cargo test` (two seconds); `mtg-sim` runs any number.

## 8. Combat damage assignment

**Rules basis.** CR 510.1a–e (each creature assigns its damage; a blocked creature
divides it as its controller chooses among the creatures blocking it — damage assignment
order no longer exists; the total assignment is checked), 510.4 (first strike and double
strike steps), 702.2c (deathtouch: any damage is lethal), 702.19b–e (trample and trample
over planeswalkers: lethal damage counts damage already marked and the damage the other
creatures assign in the step), 702.22h–k (banding: the defending player divides the
damage of an attacker its creature with banding blocks; a band is blocked together).

**The check** (`properties::damage::check`). A random combat: one to three attackers
(power 0–4, toughness 1–4; trample, trample over planeswalkers, deathtouch, first strike,
double strike and banding at random; attacking bands) attacking the defending player, a
planeswalker (loyalty 1–4) or a battle (Invasion of Segovia), and up to three blockers
(banding, deathtouch, first strike, damage already marked) blocking at random; one case in
eight has two tramplers in a band blocked together. Before each combat damage step, the
oracle computes from the rules alone which creatures assign combat damage, to what, and
which joint assignments are legal. Then for every joint assignment in a superset (every
division of each creature's damage among the recipients the rules or the engine name),
the step is played on a copy of the game with agents answering that assignment (and, when
the engine asks in which order tramplers sharing a blocker assign, every order): the damage
dealt must be the assignment exactly when the rules allow it, and otherwise the engine's
default. Cases whose declarations the engine changed (an illegal block) or with more than
600 joint assignments are skipped.

**Scope.** 60 combats in `cargo test` (about 3 seconds); `mtg-sim` runs any number.

## 9. Legal-action exactness

**Rules basis.** CR 117.1 (what a player with priority may do), 601.2–601.3, 602.2, 602.5
(casting, activating), 305.1–305.2 (land plays), 116.2 (special actions), 118.3 (costs that can't
be paid), 601.2c (targets).

**The property.** What a player is offered at priority can be taken, and what isn't offered
can't be, for a reason the rules give.

**The check** (`mtg_api::exact::check`). At a priority decision, everything the player could try is
tried: casting each card of theirs in their hand, their graveyard, exile and the command zone, in each
way its faces and keywords give; activating each activated ability of each permanent and of each of those
cards, other players' permanents included; playing each land; turning up each face-down permanent;
suspending, foretelling and plotting. Each is tried on copies of the game as it is and with plenty of mana
of every type in the player's pool, with the engine's own payment, first with the engine's default choices,
then with several others (for a spell with assist, another player's help too). An activation skips the check the list uses
(`Game::activate_ability_unchecked`), so the two can't agree by construction. Every other way of casting
those cards the engine knows of (an alternative cost, without paying, face down) and everything else that's
listed (a card of a library or of another player's, the other special actions) are tried too; for these the
list and the outcome are compared, but no reasons are read.

* An action listed must be possible with plenty of mana. One only plenty of mana pays for is a violation
  unless it's one of the favorable assumptions registered as `castability-is-optimistic` (restricted mana,
  objects counted for mana and for convoke, improvise or delve, a reduction that depends on a choice: one of the
  player's own objects that changes costs by a target or a condition, not any that changes them); the
  list for external agents (`mtg_api::legal`) leaves those out, and must not leave out anything that's
  possible.
* An action not listed must be impossible. If only its mana is missing, the player's mana abilities are
  activated one by one in several orders: a spell that can be paid for then should have been listed.
* The **reasons** against each action are worked out from its Oracle text, printed types and the public
  state of the game, never from the engine's compiled abilities. A *hard* one rules the action out (a
  sorcery on another player's turn, CR 307.1; an ability with {T} of a tapped permanent; another player's
  ability; a second land; a legendary sorcery without a legendary creature): listing or taking it anyway is
  a violation. A *soft* one may (an object says "can't cast"; a cost other than mana). A missing target is a
  reason only for targets the action itself needs: not for those of a permanent spell's abilities, nor for ones
  that may be none ("up to one target creature"; 115.1a, 115.1d, 115.6). An action that's
  impossible for no reason found is a violation too. The counts by reason are printed, and
  `MTG_EXACT_REASONS=FILE` gets the cards behind each soft one, to be read against their texts.

**Scope.** `cargo test -p mtg-api --test exact_actions` plays a few random games; `mtg-sim --properties
--property actions` checks every 5th priority decision of each player of random games of 2, 2, 3 and 4
players, and `mtg-sim --every-card --exact N` every `N`th one inside the every-card fuzz.

## 10. The layers don't depend on the order things are listed in

**Rules basis.** CR 613.7 (timestamps), 613.8a–c (dependencies), 613.7m (the only order the rules take from
the players).

**The property.** With the lists of permanents, exiled cards, objects in the command zone and continuous
effects reversed or shuffled on a copy of the game (each object and effect keeping its timestamp), every
object's characteristics and controller come out the same.

**The check** (`properties::layer_order::check`) runs at the decisions property 9 looks at. What the
characteristics should *be* is compared with an independent implementation by `mtg-tools layers-diff`
(`crates/mtg-layers-ref`), which shuffles the lists it's given too; this property adds the boards
it can't translate.

## 11. A copy of an ability or spell does what the original does

**Rules basis.** CR 707.10 (a copy of a spell or ability has its characteristics and every choice made for
it; it isn't cast or activated), 707.10b (a copy of an ability has the same source), 707.10f (a copy of a permanent
spell becomes a token).

**The check** (`properties::copies_resolved::check_card`), for every card of the pool. In a small fixture,
each of its activated abilities is activated (from the battlefield, the hand and the graveyard), and its
triggered abilities trigger as it enters, as spells are cast, as it attacks, as turns begin and as it goes
to the graveyard; a card that isn't a land is cast from the hand and the graveyard in every way it can be there
(normally, as another of its faces or halves, for an alternative cost such as dash, escape or flashback). Each time
the ability or spell is on top of the stack, the game goes on twice: the original resolves, or a copy of it
(`copy::copy_spell`: Strionic Resonator, Lithoform Engine, Twincast) resolves in its place. With the same choices, the
two boards must be equal; after a permanent spell they're compared again as the next turn begins.

What's compared is the board (as in property 5), each permanent's types, colors and abilities, the cards in hands
and libraries, and how many continuous effects, replacement effects, delayed triggered abilities and extra turns
there are. A spell is cast three times: with the engine's defaults, with random choices, and with random choices
and every optional cost paid (kicker, buyback, offspring, ...).

**Allowed differences.** The original spell's card, and with it rebound (702.88a) and cipher (702.99a: only a card is
encoded; a copy that asks for a creature to encode it on is a violation). Spells whose text asks what mana was
spent on them, where or when they were cast ("if this spell was cast from your hand") or for other spells aren't
compared: a copy wasn't cast (CR 707.10), and "another spell you've cast" includes, for a copy, the original (Burrog
Barrage). Nor are tokens that go on counting the cards in graveyards, where the copy leaves none (Sound the Call).
A difference after a permanent spell is allowed if the permanent's text (without reminder text) tells the token that
the copy becomes from the card (`tells_a_token_apart`): it asks whether or from where it was cast (or whether it escaped,
702.138b), speaks of tokens it doesn't create itself ("creature tokens you control get +1/+1"), or brings it back to the battlefield, which a token
never comes back to (111.8). Face-down spells aren't cast: a copy of one is face up (register
`a-copy-of-a-face-down-spell-is-face-up`).

Property 5 also copies planeswalkers and battles with a Clone-like card now, not only as tokens.

**Scope.** Every 200th card in `cargo test`; `mtg-sim` checks the whole pool (about a quarter of an hour).

## 12. The multiplayer variants

Properties 1–4 over games of the variants free-for-all games never reach: `--kind range` (five players with
a range of influence of one, CR 801), `2hg` (Two-Headed Giant, CR 805 and 810: shared team turns),
`emperor` (six players, CR 809) and `grand-melee` (eight players, two turn markers, CR 807). In each,
players also concede at random (CR 104.3a), so that players leave mid-game (CR 800.4) and team
turns go on with one player (CR 805.10c). A rotation of the seats also rotates the teams, ranges and
starting player. In a Grand Melee, whose turns are played by turns, a reversed action is checked right after it,
before another marker's turn goes on.

`mtg-tools combat-diff` and `settle-diff` check these variants' combat and state-based actions against
independent implementations; `crates/mtg-fuzz` plays free-for-all, Commander and Brawl games.

## 13. The hidden cards shown are those the effect entitles

**Rules basis.** CR 400.2, 401.2, 401.5, 701.20 and 701.20e (revealing, looking at), 701.22a (scry), 701.23
(search), 701.25a (surveil).

**The check** (`mtg_api::shown::check`, at every decision of property 6's games). The cards of libraries
and of other players' hands a decision offers must be ones the Oracle text of what's resolving (or being
paid for) entitles the player to: a search, any card of that library, and when the text describes them in
plain types ("a basic land card"), exactly the library's cards of that description; "look at the top N",
"reveal the top N", scry and surveil N and the keywords that say so, no card below the Nth from the top, and for a
scry or surveil exactly that many; anything else, none. Between spells and abilities, only the top card of a
library, and only with something saying so (CR 401.5).

## 14. Mana payment with cost changes and "as though" mana

Property 7's boards, with one or two of these on half of them: Helm of Awakening, Etherium Sculptor,
Training Grounds (its minimum of one mana), Trinisphere (a minimum total cost), Fist of Suns or an alternative
cost of the card's own, Chromatic Orrery (any mana as any color), Sunglasses of Urza (white as red), Vizier of the
Menagerie (mana of any type for creature spells); and half the subjects are activated abilities of
creatures. The oracle works out the total costs by CR 601.2f from their texts, one for each way of announcing the
hybrid and Phyrexian symbols (601.2b), and searches the payments as in property 7 with what "as though" lets
each mana pay (609.4b: it doesn't change the cost). The engine's payment must spend exactly the mana of one of
those totals.

On a quarter of the boards the cost also has "pay N life" (an additional cost of the spell, or a part of the
ability's cost), with Mana Confluence (life to pay for its mana) and Pristine Talisman (life gained as it makes
mana) among the sources and one of these on two in five of them: Glacial Chasm (damage prevented), Furnace of Rath
(damage doubled), Ashiok, Wicked Manipulator (paying life exiles cards instead) and K'rrik, Son of Yawgmoth (2 life
for {B}). The oracle adds up the life in the order CR 601.2g–h gives: what the mana abilities take and give, then the
cost's own payments, none of which may be more than the player has (119.4). Some cases are left open, so that
the engine may pay or not (`Payable::may`): whether several payments under Ashiok are one, and a cost paid with
life alone that needs the life mana abilities gain (none can be activated meanwhile, 601.2g; the player can activate
them before).

On an eighth of the boards more mana is added as permanents are tapped for mana, by a triggered mana ability of a
permanent (Mana Flare), of a plane (Eloren Wilds) or a delayed one (High Tide): the oracle adds it to what the source
makes (605.4a), as mana that isn't the source's own, so neither snow nor restricted.

## Bugs found

Each was fixed, with a regression test citing the rules:

| Property | Bug | Rule | Fix | Test |
|---|---|---|---|---|
| seat | A player's opponents were listed in seat order, so defaults among them (the defender of an attack the engine declares when a declaration breaks a requirement) depended on seats | 101.4, 508.1d | `Game::opponents` lists them in APNAP order | `tests/cr/r101_004_opponents_in_apnap_order.rs` |
| seat | Choices made at random ("target opponent chosen at random", random picks among objects) shuffled candidates listed in seat order | 101.4 | `Game::sort_apnap` before shuffling | same file |
| seat | A target reselected at random (Grip of Chaos: "reselect its target at random") was drawn from the candidates in seat order; found in games with decks of the cards of cards7-history | 101.4 | `Game::sort_apnap` before drawing (`target_rules::reselect_at_random`) | same file (`a_target_reselected_at_random_is_drawn_in_turn_order_not_seats`) |
| seat | Targets that must go together ("two target cards from an opponent's graveyard") were replaced, when they didn't, by the first group among the candidates in seat order | 101.4, 601.2c | candidates in APNAP order for the replacement group; since Dec 23 the targets chosen that fit are kept and the player chooses the rest (register `together-targets-replaced-by-the-first-group`) | same file |
| seat | A choice of objects that must go together and isn't a target (Jötun Grunt's cumulative upkeep: "two cards from a single graveyard"; Night Soil's activation cost) answered with objects that don't was replaced, when the objects that went together were too few, by the first group among the candidates in seat order | 702.24a, 601.2h, 101.4 | the chosen objects that can be part of a group are kept and the player chooses the rest among those that complete it (`target_groups::fit_together`; register `together-choice-completed-by-the-player`) | `tests/cr/r702_024a_cards_from_a_single_graveyard_completed_by_the_player.rs`; `tests/properties/seat_symmetry.rs` (`cards_from_a_single_graveyard_are_completed_whatever_the_seats`) |
| seat | When several players lost at once, only the first in seat order had their objects leave the game (for the next ones the game was already over) | 104.4a, 800.4a | players losing together leave together, once all have lost (`Game::finish_leaving`) | `tests/cr/r800_004a_players_leaving_together.rs` |
| seat | Players losing at once were handled in seat order, so what happened as the first of them lost (effects ending, characteristics recomputed) depended on seats | 101.4, 104.4a | in APNAP order | same file |
| seat | A player whose cards outside a subgame left it with them (they lost the subgame) had their main-game hand and permanents put into their library as the subgame ended, as though brought into it | 730.4, 730.5, 800.4a | such cards are left in the main game | same file |
| seat | Who goes first in a subgame was drawn among the players in seat order; cards returning from a subgame were created in seat order | 730.2, 101.4 | APNAP order | `tests/properties/seat_symmetry.rs` (`a_subgame_is_seat_symmetric`) |
| seat | The objects entering the battlefield together that a player orders were listed (and, with no answer, timestamped) in the order the moves were proposed, often an order of object ids, which follow seats | 613.7m, 101.4 | each player's listed by owner in APNAP order, then creation order (`order_simultaneous_entries`; register `simultaneous-entries-listed-by-owner-then-creation`) | `tests/cr/r613_7m_entry_order_listing.rs` |
| seat | Attraction, scheme and planar decks were shuffled with the game's randomness and their cards made new objects in seat order, so the face-down cards in the command zone had other owners in a rotated game | 103.3a, 718.2, 101.4e | in APNAP order, each with its owner's randomness (`Game::rng_for`) | `tests/properties/seat_symmetry.rs` (`supplementary_decks_are_shuffled_and_renumbered_whatever_the_seats`, `a_players_supplementary_decks_are_shuffled_with_their_own_randomness`) |
| seat | Vanguards (and conspiracies) received their start-of-game timestamps in the command zone's order, the vanguards' in seat order | 613.7i, 613.7j, 613.7m | in APNAP order (`variants::begin_game`) | `tests/cr/r609_613_variant_timestamps.rs` (`vanguards_get_their_timestamps_in_apnap_order`) |
| copies | The exceptions of a Clone-like card's own "enter as a copy ..., except ..." applied to a copy effect it entered with otherwise: a token copy of Callidus Assassin that copied nothing as it entered had its "destroy" trigger, and so did a Clone copying it that declined the copied choice | 707.9a, 707.5, 614.12 | the exceptions belong to the copy effect the next enter-as-copy replacement creates, and are dropped if it copies nothing (`EtbInfo::own_copy_exceptions`) | `tests/cr/r707_009_copy_exceptions_and_values.rs` |
| copies | A copy's values were read as it entered, after its own copied "as this enters" ability had changed the original: a token copy of Ixidron was a face-down 2/2 | 707.2, 614.12a | the values are fixed as the copy is determined (`EtbInfo::copy_values`); interpretation `copy-values-fixed-when-determined` | same file |
| copies | A token copy of a double-faced token that was itself made "except it's 1/1" lost the exceptions or had one face on both sides; a copy of a flip card's copy lost them once it flipped | 707.3, 707.8a, 707.9b, 710.1c | what copy effects made of both faces is kept with the copiable values (`GameObject::copiable_changes`), and a flip card's copy carries both its sides so changed (`flip::except_both_sides`) | `tests/rulings/copies_of_excepted_copies.rs` |
| copies | A 1/1 token copy of a double-faced permanent had that power and toughness on a face that's no creature | 707.9b, 208.3, 208.5 | dropped for each face, as for any copy that's no creature | `tests/rulings/noncreature_copies_of_double_faced_permanents.rs` |
| copies | A copy of a Room lost the name or the colors its copy effect's exceptions gave it while a door was locked | 709.5, 707.9b | those are of neither half (`rooms::except_colors`; register `room-copy-exceptions-belong-to-no-door`) | `tests/rulings/room_copies_with_exceptions.rs` |
| copies (dynamic) | A permanent entering as a copy applied the copied values' own abilities as its "as this enters" effects, with their links rather than the links they have on the copy: a Clone of Tyrannical Pitlord didn't give the chosen creature +3/+3 | 707.7, 607.2d, 614.12 | the copy effect's id is given as the copy is determined (`EtbInfo::copy_effect`), and the copied abilities are the candidates | `tests/cr/r707_007_copied_linked_abilities.rs` |
| copies (dynamic) | An activated ability's targets and conditions were checked without its link: a Clone of Gelatinous Cube couldn't activate Dissolve on the card it exiled | 607.2a, 602.2b | `Game::can_activate` evaluates with the ability's link | same file |
| copies (dynamic) | Delayed and reflexive triggered abilities had link 0, not the link of the ability that created them: a copy of Identity Thief never returned the card it exiled (as any delayed trigger of an ability with a link would) | 603.7c, 603.12, 607.2a | they have the creating ability's link | same file |
| copies (dynamic) | Cards exiled by instructions other than "exile" (a search, a dig) were exiled with link 0: a copy of Parallel Thoughts couldn't draw from its pile, a copy of The Creation of Avacyn couldn't turn its card face up | 607.2a | every instruction sets the link its moves use (`Game::exec`) | same file |
| copies (dynamic) | The abilities a keyword stands for had link 0 even when the keyword had another: a copy of Smuggler's Buggy couldn't cast the card hideaway exiled | 707.7, 607.2a, 702.75a | derived abilities take the keyword's link (`keyword_impls::derived_by_keyword`) | same file |
| copies (dynamic) | Only the ante card itself, not a copy of it, could add a card to the ante zone | 407.3, 707.2 | the object's characteristics count, not only its card | same file |
| copies (resolved, 11) | The token that a copy of a creature spell with offspring became made no 1/1 token of its own, though the offspring cost had been paid for the original: a copy isn't cast, and the keyword asked for a spell that was | 707.10, 707.10f, 702.175a | the keyword asks only whether the cost was paid (`kw/offspring.rs`) | `tests/cr/r707_010_what_a_copy_of_a_spell_is.rs` |
| copies (resolved, 11) | A copy of a compleated planeswalker's spell became a token with all its loyalty, though life had been paid for a Phyrexian mana symbol of the original | 707.10, 702.150a; register `a-copy-of-a-compleated-spell-has-the-choice-to-pay-life` (provisional) | the choice to pay life is copied (`kw/compleated.rs`) | `tests/keywords/k702_150_compleated.rs` |
| payment | The payer didn't count the damage pain lands deal before Phyrexian life is paid, so it missed payments that needed a pain land's painless mana | 601.2g–h, 107.4f, 119.4 | `ManaSource::damage`, counted against the life left for symbols; damage sources are used last | `tests/cr/r601_002h_pain_damage_before_phyrexian_life.rs` |
| damage | A trampler's lethal damage counted only the damage of creatures assigning before it: two tramplers in a band blocked by one creature couldn't share the lethal damage; nor could two attackers with trample over planeswalkers share the planeswalker's loyalty | 702.19b–c, 510.1e | each assignment is checked counting what the later attackers could assign, then the total; an illegal total is assigned again | `tests/keywords/k702_019_trample_counts_damage_assigned_after_it.rs` |
| hidden | The cards of Attraction, planar and scheme decks kept the ids they were made with, in the deck's order, after the decks were shuffled: the order of the ids in the command zone told which card was where | 400.2, 406.3, 103.3a, 718.2 | the cards become new objects in their shuffled order (`zones::renumber_shuffled_deck`) | `crates/mtg-api/tests/hidden_information.rs` |
| hidden | Conspiracies put into the command zone stayed the same objects (no new object on a zone change), with ids in the order of the cards outside the game: a face-down one's id told which card it was | 400.7, 702.106a | new objects, in random order | `tests/cr/r400_007_conspiracies_into_the_command_zone.rs` |
| hidden | A request's `id` was the number of decisions the game had asked of every player, so a seat could tell that another player had been asked something private (whether to begin the game with a Leyline from their opening hand) | 400.2, 402.3, 103.6 | the id numbers the seat's own decisions (`ProtocolAgent`; `docs/AGENT_PROTOCOL.md`) | `crates/mtg-api/tests/hidden_information.rs` (`request_ids_dont_count_other_players_hidden_decisions`) |
| hidden | Cards looked at and then exiled face down by a separate instruction ("Look at the top two cards of target opponent's library and exile those cards face down", Petty Larceny) couldn't be looked at, though they could be cast: the offer to cast one depended on what it was | 406.3, 406.3b | the player who looked at them may go on looking at them | `tests/cr/r406_003_look_then_exile_face_down.rs` |
| determinism, snapshot | The loop watch's game states (hashes of the game at priority, CR 733.3, 104.4b) held the ids of abilities in continuous effects and of mana riders, drawn from the process-wide counter, so two runs of one game, or a game and its copy, saw different states (`--seed 41`, game 18 of 120, judge-audit-2's review) | 733.3, 104.4b | the fingerprint leaves those ids out (`ability::without_ability_uids`; register `mandatory-loop-detection`) | `tests/properties/loop_watch.rs` |
| payment (14) | Mana that could be spent as though it were mana of any color (Chromatic Orrery, Mycosynth Lattice) couldn't pay a Phyrexian symbol, so spells were neither offered nor castable | 107.4f, 609.4b | such mana pays every colored symbol (`as_though::payment_cost`) | `tests/cr/property_tests_3.rs` |
| payment (14) | "Can't reduce the mana in that cost to less than one mana" (Training Grounds) counted a Phyrexian symbol announced as life as the one mana, so an ability cost no mana | 107.4f, 118.7, 601.2b, 601.2f | the mana announced is what's counted (`hybrid_halves::reduced_to_one_mana`; register, provisional: `one-mana-minimum-counts-the-mana-announced`) | same file |
| actions (9) | Casting for a mutate cost was offered with no non-Human creature its owner owns to target | 601.2c, 702.140a | a mutating spell's target is checked too (`Game::can_propose`) | same file |
| seat, `--kind range` (12) | When the game was a draw for several players (limited range of influence), they left one by one in seat order, so the last one's objects stayed in a game already over | 104.4e, 104.5, 801.15 | they leave together (`Game::draw_for`, `finish_leaving`) | same file |
| rollback, `--kind range` and `grand-melee` (12) | Illegal actions reversed one after another counted as repetitions of a loop of mandatory actions, so a game where a player tried several of them was a draw | 104.4b, 734.1, 734.2 | a reversed action takes the choices made in it back and isn't a step of a loop (`Game::reversed_choices`, `check_mandatory_loop`) | same file |
| actions (9) | A spell with two alternative targets ("Choose target creature with mana value 3 or less. If this spell was kicked, instead choose target creature.") was offered with neither there: each was taken for one that might not be needed (Expel the Unworthy), or with one only if it was kicked, though that couldn't be paid for (Divine Resilience) | 601.2b, 601.2c | where only an optional cost gives the spell its targets, that cost must be payable too (`cost_choices::costs_for_targets`, in `Game::can_propose`) | same file |
| actions (9) | "Spend only mana produced by basic lands / creatures to cast this spell" wasn't looked at when listing what can be cast (Imperiosaur, Myr Superion) | 601.2h | the list's check of the mana, in the pool or still to be made, has the spell's own restriction too (`Mana::from_source_asked`, `may_pay_for`) | same file |
| actions (9) | An ability's reduction for a target ("This Equipment's equip ability costs {2} less to activate if it targets a colorless creature.") was assumed with no such target there, as a spell's no longer was (Ghostfire Blade) | 601.2c, 601.2f, 602.2b | it counts only if the ability could have such a target (`activation_costs.rs`, `could_target`) | same file |
| payment (14) | At 2 life, the mana plan used a land that deals damage though the cost also took 2 life (a Phyrexian symbol announced as paid with life), and the cost couldn't be paid while another plan would do | 119.4, 601.2g, 601.2h | the plan keeps the life the cost's other parts take (`SpendContext::life_kept`) | same file |
| actions (9), the item's review | The check of alternative targets above left out spells whose only target comes with an additional cost other than kicker (gift, teamwork: Into the Flood Maw, Cruel Alliance), and with the kicker of a card foretold, which is face down (Tear Asunder with Dream Devourer) | 601.2b, 601.2c, 702.174m, 702.194c, 702.143a | the optional costs that change targets are those of the spell the card becomes, one without a cost of its own (gift) being free (`cost_choices::optional_costs_named`) | same file |
| payment (14), the item's review | The life kept for the rest of the cost counted what mana abilities say they take, not what they do: a payment replaced by Ashiok, damage prevented (Glacial Chasm) or doubled (Furnace of Rath), life gained (The Great Henge, Pristine Talisman), so some costs that could be paid weren't offered and one that couldn't was | 119.4, 601.2g, 601.2h, 614.6, 615.6 | the life lost and gained is what the ability's effect does with the replacement effects there (`life_changes`), payments that are replaced aren't added up (`KeywordRules::replaces_paying_life`), the life gained is there for a "pay N life" (`cost_needs::life_gained_meanwhile`), a mana ability is activated for its life alone if need be (`Planner::enough_life`), and an X that leaves mana to pay is looked at if X = 0 leaves none (Hex Parasite; `cost_order::may_leave_no_mana`) | same file |
| payment (14), the item's review | The greatest X offered for a spell didn't count mana that may be spent as though it were of another type to cast it (Vizier of the Menagerie; the card Gonti, Lord of Luxury exiled), nor did the offer to splice count it or convoke: with four Swamps the default for {X}{G} was X = 4, and the casting was reversed | 609.4b, 118.14, 601.2b, 702.47a | both are judged as the list of castable spells is (`Game::payable_with_x`, `total_cost_payable`) | `tests/cr/r107_003_x_values_offered.rs`, `tests/cr/r609_612_splice.rs` |
| payment (14), the item's review | The default X counted mana that can't be spent on the spell (Blaze with Mishra's Workshop), and the casting was reversed | 106.6, 601.2b, 601.2h | it's the greatest that such mana isn't needed for (`Game::spendable_with_x`; register `default-numbers`) | `tests/cr/r107_003_x_values_offered.rs` |
| payment (14), the item's review, by hand | The default X counted a permanent both for its mana and for being tapped to convoke or improvise: Chord of Calling with a creature that makes mana, or Whir of Invention with Sol Ring, was cast by default with an X that couldn't be paid for, and the casting was reversed | 601.2g, 601.2h, 702.51a, 702.126a | what convoke and improvise pay is settled by paying on a copy of the game (`Game::pay_for_spell`, in `spendable_with_x`), with a quick count before their choices are tried (`mana_abilities::could_be_enough`) | `tests/cr/r107_003_x_values_offered.rs` |
| payment (14), the item's review, by hand | The greatest X offered, and a spell's default, didn't count what a mana ability that costs mana adds: with five Swamps and Cabal Coffers, X = 5 for Consume Spirit though X = 6 can be paid for | 107.3a, 601.2b, 605.3a | the mana available counts what each such ability makes beyond its cost, once there's mana to pay that (`mana_abilities::potential_mana_count`) | same file |
| payment (14), the item's review, by hand | Creatures tapped to convoke were taken to pay as many colored symbols as possible, though life may pay a Phyrexian one (or {B} with K'rrik, Son of Yawgmoth): with convoke from Wand of the Worldsoul, one black creature and no mana, Dismember wasn't offered | 702.51a, 107.4f | ways that pay fewer colored symbols are tried too where life may pay one (`kw/convoke.rs`, `remaining`) | `tests/keywords/k702_051_convoke.rs` |
| payment (14), the item's review, on random boards | A payment for a spell with delve that needs the card of a permanent sacrificed for its mana was given up when the cheapest one used the card of a permanent whose ability takes another object too (Overeager Apprentice), though another's would do (Lotus Petal): Empty the Pits was offered with X = 3, and the casting was reversed | 601.2g, 601.2h, 702.66a | such a permanent's card isn't planned with (`mana_abilities::units_for`) | `tests/cr/r702_066a_delve_on_small_boards.rs` |
| actions (9), the item's review | "Spend only mana produced by Treasures to cast it this way" (Security Rhox) wasn't looked at when listing what can be cast for that alternative cost; the check, which hadn't tried the engine's own alternative costs, now does | 118.9, 601.2h | the list's check has the rules of the way of casting (`payment_rules::spell_rules_for`) | same file |
| rollback (12), the item's review | A player who tried an illegal action each time they had priority kept a loop of mandatory actions from being recognized (the game went on to the action limit), and counted as a player who acts in a fragmented loop | 104.4b, 733.3, 734.1, 734.2 | the watch looks at each pass, and at an action only once it's taken (`Game::check_mandatory_loop`, `shortcuts::record_choice`) | `tests/cr/r732_shortcuts.rs` |
| determinism, the item's review | Between builds: the actions and costs a player is offered were listed in the order the linker placed the keyword registrations in, so a seed could play another game in another build, and a transcript's answers by number choose something else (`--random-decks --seed 4242`, game 40, which offers a plot and a suspend on turn 1) | — | the registry is ordered by type path (`kw::registry`) | `tests/properties/determinism.rs` |
| actions (9) | The automatic payment looked at permanents alone: a spell only Simian Spirit Guide in hand or Jack-o'-Lantern in the graveyard could pay for wasn't offered | 113.6m, 601.2g, 605.3a | mana abilities of cards in the player's hand and graveyard that function there pay as a last resort, never exiling a card the rest of the cost takes (`mana_abilities.rs`, `cards_with_mana_abilities`; register `automatic-mana-payment`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9) | Mana abilities that cost energy weren't used to pay (Aether Hub, Servant of the Conduit, Conversion Apparatus) | 107.14, 118.3, 605.3a | they do while the player has the energy, leaving what the rest of the cost takes (`SpendContext::energy_kept`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9) | Nor were those that forage (Thornvault Forager) or collect evidence (Cryptex) | 701.59a, 701.61a, 605.3a | each way to pay them is planned (`ways_to_pay`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9) | Nor were those with a number to choose in the cost: storage lands, the Mana Batteries, Hazel of the Rootbloom, Wizard's Rockets | 107.3a, 602.2b, 605.3a | one source for each value of X there's enough for, only one of which is used; the planned X is announced | `tests/cr/property_tests_3_payments.rs` |
| actions (9), by hand | Nor was the one that untaps an opponent's land (Benthic Explorers) | 106.7, 605.3a | planned once for each land it could untap, with the mana that land could produce | `tests/cr/property_tests_3_payments.rs` |
| actions (9) | A permanent an ability sacrifices as its cost couldn't be tapped for another ability's mana first (ED-E, Lonesome Eyebot for Moonsnare Prototype) | 601.2g, 601.2h, 602.2b | only a cost that taps it keeps it from that | `tests/cr/property_tests_3_payments.rs` |
| actions (9) | "Can't be the target of spells" (Dense Foliage), "of spells or activated abilities" (Peace Talks) and hexproof from activated abilities (Volatile Stormdrake) were looked at only once the spell or ability was on the stack, so one with no other target was offered; and there the ability of a spell on the stack (Ulamog, the Ceaseless Hunger's "When you cast this spell") counted as a spell | 113.3, 113.7, 601.2c, 602.2b, 603.3d | a spell, an activated and a triggered ability are told apart before they're on the stack (`Ctx::casting_card`, `Ctx::activating`) and there (`target_rules::source_is`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9), by hand | What a split card, an Adventure or another face could target was judged by the card's characteristics in the hand, not those of the spell it would be: Wax (green) wasn't offered with only Black Knight (protection from white) there, Wane being white | 601.2c, 702.16b, 709.3a, 709.3b | its targets are judged with the spell's characteristics (`Ctx::casting_as`, `spell_preview::choosing_targets`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9) | The options of the protocol left out an equip ability that could be paid for only with one creature as its target (Neurok Stealthsuit with Dwarven Mauler), when none of the choices tried took it | 601.2c, 601.2f | each candidate for the first target is tried (`legal::can_take`) | `crates/mtg-api/tests/castable_spells_offered.rs` |
| layers (10) | Two copy effects made at one time (Masterwork of Ingenuity entering as a copy of another, whose copied ability makes it a copy of something else) applied in the order they were listed in, not the order they were made in | 613.7, 707.5 | copy effects are ordered by timestamp, then by the order they were made in | `tests/properties/layer_order.rs` |
| payment (14), the second review, on random boards | Energy was counted for every mana ability that costs some, as though there were enough for all: with one {E}, two Servants of the Conduit and Dwarven Hold with two storage counters, Scathe Zombies ({2}{B}) wasn't offered, and the greatest X offered for Blaze could be one too small | 107.14, 118.3, 601.2g, 605.3a | what each could still add is weighed by the energy left (`mana_abilities.rs`, `Planner::capacity_without`, `most_together`) | `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` (`energy_is_kept_for_the_source_that_needs_it`, `the_greatest_x_spends_energy_where_it_makes_the_most`); `tests/cr/r605_003_counters_and_cards_for_mana_on_small_boards.rs` |
| payment (14), the second review, on random boards | Two mana abilities that collect evidence (two Cryptexes) wanted the same cards, as did one and a cost that collects evidence, and either took a card with a mana ability of its own (Jack-o'-Lantern) that the payment needed: what needs both wasn't offered | 118.3, 601.2g, 701.59a | sets of cards that share none are planned too, cards that make mana last (`kwa/evidence_forage.rs`, `evidence_ways`; `cost_order.rs`) | `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` (`two_mana_abilities_collect_evidence_with_different_cards`, `a_card_that_makes_mana_isnt_collected_as_evidence_too`); `tests/cr/r605_003_counters_and_cards_for_mana_on_small_boards.rs` |
| payment (14), the second review, on random boards | By default convoke and improvise tapped a creature or artifact whose mana the rest needed, though one that couldn't make mana was there: March of the Multitudes with Birds of Paradise and a Llanowar Elves that came this turn was offered, and the cast reversed (older than this item) | 302.6, 601.2g, 601.2h, 702.51a, 702.126a | those that couldn't be tapped or sacrificed for mana now come first, then sets of the others (`mana_abilities::used_up_for_mana`; `kw/convoke.rs`, `kw/improvise.rs`) | `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` (`creatures_that_cant_make_mana_convoke_first`, `the_creature_whose_mana_isnt_needed_convokes`); `tests/cr/r605_003_counters_and_cards_for_mana_on_small_boards.rs` |
| payment (14), the second review, on random boards | By default delve exiled the card a planned mana ability needed (Cryptex's evidence, for Treasure Cruise given convoke by Wand of the Worldsoul), and the cast was reversed | 601.2g, 601.2h, 701.59a, 702.66a | delve takes cards the plan doesn't need (`mana_abilities::not_needed`, `kw/delve.rs`) | `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` (`delve_leaves_the_cards_that_mana_abilities_need`); `tests/cr/r605_003_counters_and_cards_for_mana_on_small_boards.rs` |
| payment (14), the second review, by hand | Each value of {X} in the cost of Wizard's Rockets counted as one of the eight mana abilities that cost mana which are tried; at most 40 storage counters were planned to be removed; and a repeatable ability was planned as often as the spell alone needs mana, not what another mana ability costs (Thermopod for Henge of Ramos) | 107.1c, 107.3a, 601.2b, 602.2b, 605.3a | the eight are counted by ability, the greatest number there is of use is planned too, and the others are planned for a filter's cost as well (`mana_abilities/filters.rs`, `plan_with_filter`; `ways_to_pay`) | `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` (`the_values_of_x_of_one_ability_dont_count_as_several`, `a_storage_land_with_many_counters_pays_for_as_much`, `an_ability_is_repeated_for_another_mana_abilitys_cost`) |
| payment (14), the second review, with every mana ability of the pool; actions (9) | Two mana abilities were never used to pay: Yurlok of Scorch Thrash's ("Each player adds {B}{R}{G}.") and Pili-Pala's ("{2}, {Q}: Add one mana of any color."), so with two Plains, Sunbird Standard and a tapped Pili-Pala Red Sun's Twilight wasn't offered | 107.6, 302.6, 601.2g, 605.3a | what the player paying adds is planned, and {Q} of a tapped permanent that hasn't come this turn (`production_units_raw`, `sources_inner`) | `tests/cr/r605_003_every_mana_ability_pays.rs`; `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` (`mana_each_player_adds_pays`, `a_mana_ability_that_untaps_its_permanent_pays`) |
| actions (9), the second review: a fault of the check | The reminder text of hexproof and shroud ("can't be the target of spells or abilities") switched off the check whether a target exists on any board with such a permanent | 601.2c | reminder text is left out (`exact.rs`, `simple_targets_exist`) | none of its own: property 9 itself |
| actions (9), final runs | "Sacrifice all permanents you control" kept each of them from being sacrificed for its mana first: Kaervek's Spite wasn't offered with two Swamps, an Island and Terrarion | 601.2g, 601.2h | it takes those there are once the mana abilities are activated (`cost_needs::need_of`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9), by hand | By default Heirloom Epic tapped a creature whose mana the rest needed, as convoke did | 601.2g, 602.2b | its choice looks at the rest with those creatures tapped (`cast_rules::default_taps`) | `tests/cards/m_heirloom_epic.rs` |
| hidden (13), final runs: a fault of the check | Searches for several cards ("an Island card, a Swamp card, and a Mountain card") were read as for the first only | 701.23a | they aren't judged by type (`shown.rs`) | its unit test |
| actions (9), final runs: a fault of the check | "Earthbend 3" needs a target its rule alone names, so Earthshape was reported with no land there | 701.66a | the check knows it (`exact.rs`) | `exact.rs`, `the_targets_a_spell_needs_are_read_from_its_text` |
| payment (14), the review after the merge, by hand | The greatest X offered, and convoke's default, didn't count a mana ability that needs a color another one makes: with Selvala, Heart of the Wilds, Prismatic Lens, a Swamp and Shivan Dragon, X stopped at 2 for Blaze though X = 4 can be paid for, and casting a {5}{R} spell with convoke by default was reversed | 107.3a, 601.2b, 601.2g, 605.3a | the count of the mana there could be has the types such abilities make (`mana_abilities/filters.rs`, `yields`) | `tests/cr/r107_003_x_values_offered.rs`, `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` |
| payment (14), the review after the merge, on random boards | Mana that may be spent only on some abilities, or on some as though it were of any color, wasn't planned for the cost of a mana ability it pays for: with Dalakos, Crafter of Wonders and Izzet Signet Goblin Electromancer wasn't offered, nor was a red spell with a Forest, Blood Celebrant and Agatha's Soul Cauldron | 106.6, 609.4b, 601.2g, 602.2b, 605.3a | such a cost is planned as it's paid (`Game::mana_ability_spend`) | `tests/cr/r605_filter_mana_abilities.rs` |
| payment (14), the review after the merge, on random boards | Several mana abilities that cost mana were planned with energy the rest of the cost takes: Demon of Dark Schemes' ability was offered with just its four {E}, Aether Hub, Cascade Bluffs and Graven Cairns, and a payment with Aether Hub was tried, and reversed, where Mana Confluence would do | 107.14, 118.3, 601.2h, 602.2b, 605.3a | the energy and the life they take together are counted (`mana_abilities/filters.rs`, `Outline`) | `tests/cr/r605_003_mana_abilities_that_share_what_they_cost.rs` |
| payment (14), the review after the merge, by hand | By default Heirloom Epic tapped no creature where one's mana can't be spent on it (Beastcaller Savant with three Wastes), and the activation was reversed; with two Llanowar Elves alone it was offered, each of them counted twice | 106.6, 118.3, 601.2g, 601.2h, 602.2b | the offer and the default both judge the rest with those creatures tapped, the default with the mana that may be spent on it (`cast_rules::payable_with_taps`) | `tests/cards/m_heirloom_epic.rs` |
| payment (14), the review after the merge, by hand | By default harmonize tapped a creature with power 0 for nothing (Birds of Paradise beside five Mountains, for Wild Ride) | 702.180a | none comes before one that takes nothing off (`kw/chosen_permanent.rs`) | `tests/keywords/k702_180_harmonize.rs` |
| payment (14), the review after the merge, on random boards | An ability whose cost exiles a card from the graveyard wasn't offered where only the card of its own permanent, sacrificed for mana, could pay for that (Hostile Desert after Rain of Filth) | 113.7a, 601.2g, 601.2h, 602.2b | it counts as any other permanent does (`cost_order::mana_permanents_for`) | `tests/cr/r601_002g_exiled_card_sacrificed_for_mana.rs` |
| payment (14), the review after the merge, on random boards | The default X for a spell with delve left out the card of a permanent sacrificed for its mana where there was also mana that can't be spent on the spell: 0 for Empty the Pits with four Swamps, Lotus Petal and Mishra's Workshop, though X = 1 can be paid for | 106.6, 107.3a, 601.2b, 702.66a | such cards count for each X (`Game::spendable_with_x`, `kw/delve.rs`, `could_be_fed`) | `tests/cr/r107_003_x_values_offered.rs` |
| payment (14), the review after the merge, on random boards | A cost that takes a tapped creature wasn't offered with one tapped for its mana where the mana also goes through a filter, or comes from a permanent that can make less once it's used: Spider-UK's web-slinging {2}{W} with Birds of Paradise, Azorius Signet and a Plains. Where that creature's mana can't pay for the spell (Hydraulic Helper), its default payment was reversed | 601.2g, 601.2h, 602.2b, 702.188a | what a payment found taps counts (`cost_rules::payable_tapping_first`), and otherwise the creature is tapped first and the rest planned anew (`mana_abilities/filters.rs`, `tapping_at_first`) | `tests/cr/property_tests_3.rs` |
| payment (14), the review after the merge, on random boards | What's chosen by default for a spell's costs counted mana that can't be spent on it, so the cast was reversed though another choice could be paid for: Wild Ride (harmonize {4}{R}) with two Mountains, Ancient Ziggurat, Palladium Myr and Memnite tapped the Myr for harmonize; Annihilating Glare ("pay {4} or sacrifice an artifact or creature") with a Swamp, four Ziggurats and Memnite paid {4}; Johann's Stopgap with two Islands and two Ziggurats wasn't bargained | 106.6, 118.8, 601.2b, 601.2g, 601.2h, 702.166a, 702.180a | the first choice that mana that may be spent on the spell can pay for is the default, if there's one (`cost_choices.rs`, `Announcing::spendable`) | `tests/cr/r106_006_defaults_with_mana_that_can_be_spent.rs` |
| payment (14), the review after the merge, on random boards | The default X of a spell cast by returning a tapped creature (web-slinging) didn't count one that has to be tapped for mana first though its mana can't pay for the spell | 106.6, 107.3a, 601.2g, 702.188a | such a cost is judged by paying it on a copy of the game (`Game::spendable_with_x`) | `tests/cr/r107_003_x_values_offered.rs` |
| payment (14), the review after the merge, on random boards | A cost that exiles a card from the graveyard wasn't offered where the last card had to be tapped for its own mana before it's sacrificed for more (Fungal Plots' "{1}{G}, Exile a creature card from your graveyard" with only Phyrexian Altar and Llanowar Elves), nor where it's a land its own mana ability sacrifices with its last counter (Gemstone Mine) | 601.2g, 601.2h, 602.2b, 605.3a | both are among the ways tried (`mana_abilities::ways_to_feed`, `FedFirst::tapped`) | `tests/cr/r601_002g_sacrificed_to_anothers_mana_ability.rs` |
| payment (14), the review after the merge, on random boards | A cost that takes a tapped creature didn't count one whose mana ability costs counters, has {X}, or taps the creature itself without {T}: Halo Fountain's first ability wasn't offered with Rasputin, the Oneiromancer and a Plains, nor with Haruspex, Seton or Grand Architect | 107.3a, 601.2g, 601.2h, 602.2b, 605.3a | each activation of such an ability is planned too, and everything a mana ability taps counts (`mana_abilities.rs`, `ways_to_pay`, `tapped_by`) | `tests/cr/property_tests_3.rs` |
| payment (14), the review after the merge, on random boards | {2/B} was planned as one mana of any type where several mana abilities that cost mana are needed: Beseech the Queen ({2/B}{2/B}{2/B}) wasn't offered with four Islands and two Chromatic Stars, nor Reaper King with six and three | 107.4e, 601.2g, 605.3a | such a payment is looked for with each of those symbols as {B} or as {2} (`mana_abilities/filters.rs`, `two_hybrid_ways`) | `tests/cr/r605_filter_mana_abilities.rs` |
| payment (14), the review after the merge, on random boards | With several mana abilities that cost mana, the card of a permanent whose own mana pays for the first of them wasn't counted as one the rest of the cost exiles: Stitched Drake ("exile a creature card from your graveyard") wasn't offered with Blood Pet, Izzet Signet and Dimir Signet, nor Tasigur, the Golden Fang (delve) with those and two cards in the graveyard. Nor was a symbol that life could pay counted as one that needs mana where there's too little life: Tasigur wasn't offered with K'rrik, Son of Yawgmoth, 1 life, Reckless Barbarian, an Island, Izzet Signet and Dimir Signet | 119.4, 601.2g, 601.2h, 605.3a, 702.66a | those cards and symbols are planned with as well (`mana_abilities/filters.rs`, `begun_and_rest`, `Part::new`) | `tests/cr/r605_filter_mana_abilities.rs`, `tests/cr/r601_002g_filters_and_fed_cards_on_small_boards.rs` |
| payment (14), the review after the merge, on random boards | Petalmane Baku's "{1}, Remove X ki counters from this creature: Add X mana of any one color." was planned only once for a payment: a {R}{R}{B} spell wasn't offered with three counters and two Wastes. Probing the planner's other limits: Phyrexian Obliterator ({B}{B}{B}{B}) wasn't offered with four Forests and Orochi Leafcaller ("{G}: Add one mana of any color."), as no mana ability that costs mana was planned more than three times; nor a {W}{R}{G} spell with Sand Silos' six storage counters and Prismite ("{2}: Add one mana of any color."), as no more mana was planned than the spell and two such costs take. Of two Jack-o'-Lanterns in a graveyard, only the one that Cryptex's evidence takes was tried | 107.3k, 118.3, 601.2g, 602.2b, 605.3a, 701.59a | such an ability is planned as often as the cost takes mana (up to eight times), with X as far as its counters go, and as much mana as all the costs take; and two are alike only if the same costs could take both (`mana_abilities/filters.rs`, `filters_again`, `more_for_costs`, `Outline`) |
| actions (9), the review after the merge: a fault of the check | "No legal target there" explained why a spell couldn't be cast with targets it doesn't need: those of a permanent spell's abilities, and ones that may be none ("up to one target creature") | 115.1a, 115.1d, 115.6, 601.2c | only the targets the spell itself must have count (`exact.rs`, `targeting_now`, `target_optional`) | `exact.rs`, `the_targets_a_spell_needs_are_read_from_its_text` |
| actions (9), the runs after the merge: a fault of the check | A spell with assist that only another player's help pays for (Out of Bounds in a game of four players) was reported as unpayable: such help was tried at random only | 702.132a | it's tried with the player who has the most mana paying what they can, as the protocol's options are (`exact.rs`, `take`) | `exact.rs`, `a_spell_with_assist_is_tried_with_another_players_help` |
| actions (9), the review of cards7-history, on decks of its cards: a fault of the check | A spell that only another player's help pays for was reported as unpayable when a permanent gives it the assist (Yume, Chronicler of Valor; All Good Things... with four lands), since only the card itself was looked at | 702.132a | that help is tried whenever a permanent's text speaks of assist too | `mtg-api/src/exact.rs` (`a_spell_given_assist_is_tried_with_another_players_help`) |
| actions (9), the runs after the merge: a fault of the check | Of "Activate only during your turn, before attackers are declared" only the first half was read: Wu Longbowman's ability was reported as missing after combat | 506.8a, 506.8d, 506.8g, 602.5b | the first declare attackers step of the turn, or what comes after it, is a reason (`exact.rs`) | `exact.rs`, `an_ability_for_before_attackers_are_declared_isnt_missed_after_that` |
| actions (9), the every-card runs after the merge | Mana abilities were counted though a part of their cost can't happen: with Quark, Humble Proprietor ("You can't sacrifice Treasure tokens.") what only Treasures could pay for was offered (Bubbling Cauldron's "{1}, {T}, Sacrifice a creature"), and what only Wall of Roots could pay for with Solemnity ("Counters can't be put on artifacts, creatures, enchantments, or lands."), and then it couldn't be paid for | 101.2, 118.3, 601.2g, 601.2h, 602.2b, 605.3a, 614.17b, 701.21a | those parts of a mana ability's cost are judged as when it's paid (`mana_abilities.rs`, `sources_inner`) | `tests/cr/property_tests_3_payments.rs` |
| actions (9), the final runs after the merge | The mana a delayed triggered ability adds as a land is tapped for mana wasn't counted: with two Chaos Moons' "until end of turn, ... whenever a player taps a Mountain for mana, that player adds an additional {R}" one Mountain pays for Hardened Berserker ({2}{R}), which wasn't offered; nor were spells High Tide's {U} pays for. The same for planes (Eloren Wilds) and vanguard cards (Sisay), and for abilities that trigger additional times (Forsaken Monument with Echoes of Eternity) | 106.12a, 113.6p, 601.2g, 603.2d, 603.7, 605.1b, 605.4a | all triggered mana abilities that can trigger are counted, as many times as they trigger (`mana_abilities.rs`, `mana_triggers`) | `tests/cr/property_tests_3_payments.rs`; property 14's boards have such mana now |
| actions (9), the final runs after the merge: a fault of the check | "When target creature dies this turn, return that card to the battlefield under its owner's control." (Graceful Reprieve) was read as a triggered ability, so the missing target wasn't seen as the reason why it can't be cast | 115.1a, 601.2c | of a sentence that begins with "when", what's targeted in its event is chosen as the spell is cast (`exact.rs`, `targeting_now`) | `exact.rs`, `the_targets_a_spell_needs_are_read_from_its_text` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | The default X for a spell with convoke or improvise was judged by one way of paying its {2/G} symbols and one choice of the mana that creatures convoke, found with mana that can't be spent on the spell: {X}{2/G}{2/R} with improvise, Ancient Tomb, Memnite, Ornithopter and Mishra's Workshop was reversed, though X = 0 can be paid for (one side of the merge had this right). With more than five artifacts that improvise could tap, what mana alone pays for wasn't tried: Blaze with two lands, two Mox Sapphires, two Inspiring Statuaries, Ornithopter and Krark-Clan Ironworks took X = 13, not 15 (the other side had that right) | 106.6, 107.3a, 107.4e, 601.2h, 702.51a, 702.126a | each way and each choice is judged, with the mana that can be spent (`kw::rests_otherwise`, `Game::spendable_with_x`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | Life was miscounted where a payment both takes and gains it. Damage dealt only after the cost is paid (Haunting Wind) was taken from the life that pays for {G/P} (one side of the merge had this right). Life was paid for more symbols than the spell's other costs leave life for: {W/B/P}{W/P}{G/P} and "pay 2 life", at 5 life with a Plains and a Swamp, was reversed (the other side had this right). With Ashiok, Wicked Manipulator, symbols counted as paid with life the player doesn't have, and a life total that damage brings below 0 counted as 0 | 107.4f, 118.3, 119.4, 601.2g, 601.2h, 603.3, 704.3 | later damage isn't counted, no more life is paid for mana than the other parts leave, and a life total can be negative meanwhile (`mana_abilities.rs`, `enough_life`, `pay_mana`, `life_lasts`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | Where every way of paying has to be tried, mana that costs energy was taken first, as if it cost nothing: {3} and "pay 2 life" at 2 life wasn't offered with Servant of the Conduit, Conversion Apparatus, {E}{E}{E} and Ancient Tomb | 107.14, 118.3, 601.2g | a mana ability that costs energy takes that from others (`mana_abilities.rs`, `only_adds`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | What lets its controller pay so was sacrificed for mana before the cost was paid: {W}{B} with Phyrexian Altar and K'rrik, Son of Yawgmoth ("For each {B} in a cost, you may pay 2 life rather than pay that mana.") was offered and then reversed; the same for Chromatic Orrery's and Agatha's Soul Cauldron's mana "as though it were mana of any color" | 601.2g, 601.2h, 602.2b, 609.4b, 611.3b | a payment that uses such a permission keeps what gives it, and otherwise it's planned without (`SpendContext::kept`, `mana_abilities.rs`, `plan_by_payer`, `payment_rules.rs`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | No mana ability was activated for the life it gains if delve and the like pay all of the cost's mana ({1}{W/P}{G/P} with delve, a card, Pristine Talisman and Boon Reflection at 3 life), or if K'rrik's 2 life pay its {B} (with The Great Henge at 1 life) | 107.4f, 119.4, 601.2b, 601.2g, 601.2h | both costs include a mana payment (`SpendContext::mana_paid_otherwise`, `Req::is_mana_payment`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | The default choices for convoke, improvise and delve didn't leave what the others or the rest of the cost need, so the cast was reversed though it can be paid for: Stoke the Flames with Inspiring Statuary, Birds of Paradise, Mox Ruby and Grizzly Bears; {5} with improvise, delve, Wastes, two artifacts and two cards; delve beside Molt Tender, which exiles one of the cards, or beside "collect evidence 3"; a Food tapped for convoke and then sacrificed to forage. {4}{G} with delve, Molt Tender, two Blood Pets and one card wasn't offered: the check took delve to exile that card. Blaze with a Mountain, two Krark-Clan Stokers, four Ornithopters and two Inspiring Statuaries was cast with X = 7 rather than 8 (as on one side of the merge), as the Ornithopters were tapped, which left only the Statuaries to sacrifice; and at most X = 2 was offered where delve and convoke together pay for 6 | 107.3a, 118.3, 601.2g, 601.2h, 701.61a, 702.51a, 702.66a, 702.126a | each keyword counts on those after it if none does alone, with what they'd take (`kw/mod.rs`, `PaidOtherwise`, `left_by_those_after`, `plan_leaving`; `kw/improvise.rs`, `granter`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | Two costs that collect evidence were given the graveyard's cards one after the other: a {B} spell that collects evidence 3 wasn't offered with Cryptex, two Grizzly Bears and two Shocks | 118.3, 601.2g, 601.2h, 701.59a, 701.59b | the sets of cards one of them could take are tried (`cost_order.rs`, `sets_of_evidence`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | Where several mana abilities that cost mana are activated, the payment is planned further on a copy of the game, and it counted on objects that had come to be only there. The engine stopped as it looked for them: {2}{W}{U}{B} with two Prismatic Lenses, Ashnod's Altar, two creatures and Cryptex, whose evidence was to be the card of one of the creatures (though the graveyard had two others); and {2}{W}{U} with Hostage Taker, which was to give back Sol Ring, where the player sacrificed Grizzly Bears first | 400.7, 601.2g, 605.3a, 610.3, 701.59a | what came to be meanwhile isn't planned for (`mana_abilities/filters.rs`, `spare_whats_new`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | With mana abilities that cost mana: a permanent wasn't sacrificed for that mana once it had made its own by exiling cards or dealing damage (Cryptex and Elves of Deep Shadow for Izzet Signet); life gained by one of several wasn't counted for the others or for the spell; and Phyrexian symbols that life can't pay were planned as mana of any color | 107.4f, 118.3, 119.4, 601.2g, 601.2h, 605.3a | the order of the activations, the life each leaves and the colors of those symbols are planned (`mana_abilities/filters.rs`, `Outline`, `ByLife`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | What's paid by default for a spell with assist was settled as if no one helped, also when only another player's help can pay for it: {3}{W} with improvise and assist, Mox Pearl and Ornithopter was reversed though an opponent paid {2}, as both artifacts were tapped for improvise; so was {3}{G} with convoke, assist and harmonize, as the one green creature was to be tapped to harmonize; the default X was the greatest offered | 106.6, 107.4e, 601.2h, 702.51a, 702.126a, 702.132a, 702.180a | that player then pays first, and the rest is settled for as much help as there could be (`kw/mod.rs`, `settled_with_help`, `kw/assist.rs`, `counting_on_help`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | A creature was counted on for two parts of a cost that tap creatures: New Blood ("tap an untapped Vampire you control"), which Songcrafter Mage had given harmonize, was reversed as the only Vampire was to be tapped for both, though the Mage could be tapped to harmonize; the same with teamwork and conspire | 118.3, 601.2b, 601.2h, 702.78a, 702.180a, 702.194a | such parts are judged together, and each leaves the creatures that those paid after it need (`joint_costs.rs`, `taps_payable`, `TapsLeft`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | The halves of {2/R} symbols were settled by a check that counts a creature twice: Flame Javelin ({2/R}{2/R}{2/R}), given harmonize and convoke, was reversed with Songcrafter Mage and three Wastes, as the Mage was to be tapped to harmonize it and for the {R} of {R}{2}{2}; {2}{2}{2} leaves {3} | 118.3, 601.2b, 601.2f, 601.2h, 702.51a, 702.180a | they're settled by what the default choices pay (`casting.rs`, `total_spendable`) | `tests/cr/property_tests_3_merge.rs` |
| payment (14), the review of the merge with engine-fixes-dec24-2, on random boards | By default a creature was tapped to harmonize a spell for nothing, where its total cost has no generic mana to take off (Lightning Bolt, given harmonize) | 601.2f, 702.180a | none is tapped by default if the total cost stays as it is (`kw/chosen_permanent.rs`, `picks_for`) | `tests/cr/property_tests_3_merge.rs` |
| actions (9), the runs after the merge with engine-fixes-dec24-2: a fault of the check | An Aura spell that "can't choose an untapped permanent" (Dream Leash) was reported as castable with only untapped permanents there | 601.2c, 303.4a | the check reads that sentence as part of what the Aura may target | `an_aura_spell_that_needs_a_tapped_permanent_isnt_missed_without_one` (mtg-api) |
| actions (9), the review of the merge with engine-fixes-dec24-2 | A spell that may be cast as though it had flash "if it targets a commander" (Timely Ward) or "a permanent you control" (Flash Photography) was offered at instant speed with no such target that would be legal, and the cast was reversed | 601.2e, 601.3, 601.3b | beginning it that way takes a target of that kind that's legal now or once the card has left its zone (`spell_costs::could_be_proposed_with`) | `flash_for_a_target_is_offered_only_where_there_is_such_a_target`, `flash_for_a_permanent_you_control_is_offered_only_with_one_that_can_be_a_target`, `flash_for_a_target_counts_one_that_may_be_a_target_once_the_card_has_left_its_zone` |
| actions (9), the review of deep-review-dec25-2, on random decks of cards with permissions to cast: a fault of the check | An Aura cast with disturb (Katilda, Dawnhart Martyr) that has no creature to enchant, as the only one there had protection from white, was reported as unexplained: the check read the front face's text | 303.4a, 601.2c, 702.16b, 702.146a | the back face's characteristics are read (`exact.rs`, `candidates`) | `exact.rs`, `an_aura_spell_cast_with_disturb_isnt_missed_without_a_creature_to_enchant` |
| actions (9), the review of deep-review-dec25-2: a fault of the check | A face-down Exit Specialist that can't be turned face up under Humility, as it would have no disguise ability face up, was reported as unexplained | 116.2b, 702.37e, 702.168d | something that takes abilities is a possible reason (`exact.rs`) | `exact.rs`, `a_creature_that_loses_its_disguise_isnt_missed_as_one_to_turn_face_up` |
| actions (9), the review of deep-review-dec25-2: a fault of the check | Flash Photography ("as though it had flash if it targets a permanent you control"), with a few permanents of its player's among about thirty, was reported as offered though it can't be cast: none of the tries chose one of those few | 601.2c, 601.3b | what's offered and none of the tries completed is tried with each candidate as its first target, as the protocol does (`legal.rs`, `can_take`) | `exact.rs`, `a_spell_that_only_one_of_many_targets_lets_be_cast_isnt_reported_as_impossible` |

Not bugs in the rules, but found and handled by the properties:

* Ability ids, mana riders' ids and replacement keys are drawn from a counter shared by
  the whole process, so they differ between two runs of the same game in one process, and
  between a protocol game and its replay (a Clue's ability as a player investigates, a
  delayed trigger's ability as it triggers). The comparisons rename them consistently, and
  links too (CR 607.5), though the links of abilities effects give are now numbered per
  game (`ability_grants::FreshLinks`; `acquired_links` for continuously reevaluated
  effects, gaps-residual-2).
* Prompts name players by seat ("attacking P2") and objects by id ("Forest #53"); the
  comparison renames those.
* Properties 5–8 found these to be the rules, not bugs: a copy of a card with an "as this
  enters" choice that sets characteristics makes its own choice on top of the copied
  values (Corrupted Shapeshifter's rulings); a copy of a double-faced card that isn't
  double-faced can't transform (CR 701.27d); a copy of a Clone-like creature applies the
  copied "enter as a copy" ability too (Corrupted Shapeshifter's rulings); a copy of an
  Aura that can't enchant anything can't enter.
* Before the decks are shuffled, objects have ids in the order the decks were given (the
  hidden information property compares first requests once the opening hands are drawn).
  Registered as the policy `deck-order-ids-before-shuffle`
  (docs/interpretations/decisions-policies.md).

## Remaining gaps

* **CR 734.1's exceptions, in games.** The engine keeps the library actions of a reversed
  action (register entry `illegal-action-reversal-restores-libraries`, since Oct 28; it
  restored the whole game before). The 22 fully supported cards that can reach them
  (`KNOWN_REACHABLE` in `tests/cr/r733_001_reversal_reachability.rs`, which scans every
  fully supported card on every run) need particular combinations (Darksteel Colossus
  sacrificed to Ashnod's Altar for mana while casting a spell that then can't be cast), so
  random games rarely reach them, and the rollback property checks those reversals only
  for what they must undo (section 3); the `a_reversed_cast_keeps_` tests and
  `tests/cr/r733_001_kept_library_actions.rs` check each kind exactly.
* **Ability ids depend on the process.** They come from a global counter (`ability.rs`)
  and are assigned as abilities are first needed, so the ids in protocol requests
  (`action.ability`) differ between processes unless both play the same games in the same
  order. Answers refer to options by index, so replays work; making the ids deterministic
  would mean allocating them per game, which the caches of derived abilities (shared by all
  games) don't allow without reworking them. Registered as the policy
  `ability-ids-depend-on-the-process` (docs/interpretations/decisions-policies.md).
* **Seat symmetry compares what the canonical state shows**: the turn, players, zones and
  public objects with their status and characteristics, the stack, combat and every
  decision. Internal bookkeeping that never reaches those (and hidden-information views)
  is only compared through its effects on later decisions; snapshot equivalence and
  determinism compare the whole game.
* **Rollback checks are sampled in long games**: the first 30 actions a game's players
  start, then every fifth (each check copies and prints the whole game).
* **Copies.** The static check copies permanents in four ways and spells by
  `copy::copy_spell`. Property 11 compares the copies of abilities and of instants and
  sorceries as they resolve, in its fixture: 5,689 pairs whose text asks how they were cast
  (or that differ as section 11 allows) aren't compared, 89,508 are; a copy keeps the original's targets
  (choosing new ones, CR 707.10c, isn't covered), and abilities the fixture doesn't trigger
  aren't reached. About 720 copies couldn't be made in
  the fixture (mostly spells with no legal target there or costs it can't pay). The
  dynamic check's script is short (entering, the first four activated abilities with the
  default choices, an attack, the next turn), and it stops once the card leaves the
  battlefield.
* **Hidden information** is checked where random play goes: decisions random agents
  reach, with random decks and two fixed decks of secrets. Cards a decision shows from a
  library are checked against the texts of what's resolving (property 13), which bounds
  them: with "that many" or X, any number of the top cards passes, and the cards *told* to
  a player outside a decision's options are left to property 6.
* **Mana payment** covers the sources of the catalog (`payment.rs`): no mana abilities that cost mana
  (filter lands), no conditional mana (Eldrazi
  Temple), no convoke, delve or improvise, the cost changes and "as though" permissions of
  property 14 only, and at most five sources. (Convoke, delve and improvise, with the greatest X
  they and mana pay for, are searched on random boards of their own:
  `tests/cr/r702_*_on_small_boards.rs`, more of them with `MTG_CONVOKE_BOARDS`,
  `MTG_DELVE_BOARDS` and `MTG_IMPROVISE_BOARDS`; mana abilities that cost mana, energy, counters or cards:
  `tests/cr/r605_*_on_small_boards.rs`; X, choices of costs, hybrid symbols and costs that exile cards from the
  graveyard: `tests/cr/r601_*_on_small_boards.rs`, `tests/cr/r601_002f_hybrid_halves_with_graveyard_costs.rs`. None of
  them asks for a payment in which what's sacrificed for mana is exiled for another mana ability's cost, Blood Pet and
  then Molt Tender: those aren't planned yet, `docs/agents/engine-gaps.md`.)
* **Legal actions** (property 9) are tried with the engine's own casting and activation, so
  an action both the list and the casting get wrong in the same way shows only when a reason
  read from the texts speaks against it. Reasons are read with simple patterns: the soft ones
  ("another object or effect may forbid it") are only counted. Modes, targets, alternative
  payments and combat declarations aren't tried one by one (`castability-is-optimistic`
  lists what the list leaves open).
* **Optional costs.** `RandomAgent`, which plays the games of properties 6, 9, 10 and 13 and
  of `--random-decks`, never pays an optional additional cost (kicker, buyback) that the
  spell can do without: kicked spells come from properties 1–4's agent, the every-card
  sweep's (also with `--exact`), property 11 and the tests.
* **Numbers asked for.** `RandomAgent` also leaves every `Decision::ChooseNumber` to the
  default, so in its games no other player pays anything for a spell with assist (CR 702.132a)
  and Yume, Chronicler of Valor's "if another player spent mana to cast it" is never true:
  that comes from properties 1–4's agent, the every-card sweep's and the tests.
* **Combat damage** covers two players, blockers blocking several attackers only through
  bands, no "bands with other", no damage prevention or redirection, and no "assigns
  combat damage as though it weren't blocked".

## Results

### Final runs (verified-refresh-final, Dec 10)

Release build, 4-core machine, nothing else running, `--jobs 3`. Properties 1–4 at
`--seed 10 --games 2000` (games cycle through 2, 2, 3 and 4 players with new random 60-card
decks, up to 40 turns or 4,000 decisions). The first seat run, at 87fd708, found two
violations (games 1 and 1884: Jötun Grunt's and Night Soil's "two cards from a single
graveyard", see "Bugs found"); after the fix (749c39f, reviewed in 1fe71c3) seat was run again
on the final code. Snapshot, rollback and determinism ran at 87fd708, before that fix (which
changes only how an answer without the relationship is completed; the review checked
snapshot and determinism on 15 games and rollback on 10 of the fixed code, all held); replay
ran on the final code, 1fe71c3.

| Property | Commit | Games | Held | Decisions | Violations | Time (CPU) |
|---|---|---|---|---|---|---|
| seat | 87fd708 | 2,000 | 1,998 | 4,543,930 | 2 (games 1, 1884: fixed) | 3,645 s |
| seat | 1fe71c3 | 2,000 | 2,000 | 4,548,561 | 0 | 3,647 s |
| snapshot | 87fd708 | 2,000 | 2,000 | 4,612,787 | 0 | 5,066 s |
| rollback | 87fd708 | 2,000 | 2,000 | 2,422,342 (120,345 reversed actions checked) | 0 | 3,449 s |
| determinism | 87fd708 | 2,000 | 2,000 | 4,612,787 | 0 | 6,683 s |
| replay | 1fe71c3 | 2,000 | 1,988 + 12 slow | 1,500,287 requests | 0 | 18,517 s |

The replay run stopped twelve games at the two-minute limit (games 257, 297, 480, 620, 626, 1012, 1098, 1207, 1501, 1649, 1702, 1932), as earlier runs did: replays answer every request through JSON with whole observations, and the random answerer piles up effects. Checked again one by one with a longer limit (`--only G --slow 600`, which stops a game at 30 minutes), eight held (4,001 to 4,004 requests, 9 to 26 minutes each) and four were still going at 30 minutes (297, 620, 1012, 1207): slow games, not differences. So 1,996 of 2,000 replays held and none differed.

Properties 5–8, at 87fd708 (`--jobs 3`):

| Property | Scope | Compared | Violations | Time (wall) |
|---|---|---|---|---|
| copies | all 32,675 cards of the pool | 182,437 copies (718 not made in the fixture) | 0 | 100 s |
| copies-dynamic | all 32,675 cards (`--stride 1`): 25,215 permanents | 79,934 steps | 0 | 134 s |
| hidden | 400 games (`--seed 2`) | 85,939 decisions, 12,427,956 objects changed in the copies | 0 | 190 s |
| payment | 200,000 boards (`--seed 5`) | 73,216 payable | 0 | 32 s |
| damage | 20,000 combats (`--seed 5`), 285 skipped | 234,851 joint assignments | 0 | 23 s |

Properties 9–14 were built later: "Runs of properties 9–14" below. The copies with exceptions,
and the copies of those, joined property 5 on Dec 31 (engine-fixes-dec25-1): 291,157 copies of all
33,092 cards (714 not made in the fixture), 0 violations, 70 s.

### Runs of properties 9–14 (property-tests-3, Dec 24–26)

The first full run of each, with what it found (the bugs are in the table above), then the
runs after the development branch was merged in (Dec 25), those after the review of that, and
those after it was merged in again, with engine-fixes-dec24-2 (Dec 26).

| Property | Run | Found |
|---|---|---|
| 9, 10 | 500 games (`--property actions`, seeds 200–204): 71,408 decisions, 3,952,314 things tried, 306,964 listed; 5.87 million objects recomputed in other orders | 2 faults of the check; no layer difference |
| 9, 10 | the cards 10000–13999 (`--every-card --exact 100`): 8,000 games, 40,199 decisions, 2,494,022 things tried, 234,356 listed, of which the default choices completed 234,239; 2,978,734 objects recomputed | 44 violations: the bugs of the automatic payment and of targeting in the table, faults of the check, and copy effects with one timestamp |
| 11 | every card, 58,254 abilities and 31,254 spells copied and resolved (5,689 left out); by a Clone-like effect 184,964 copies of 33,038 cards | nothing in the copies resolved; the rest in the table |
| 12 | 300 games for each of properties 1–4 in each of the four kinds, 4,800 pairs of games | drawing when several players leave at once; an attempt that's reversed counted in a loop |
| 13 | 400 games (seed 6), 86,169 decisions, 12.4 million objects changed | one fault of the check |
| 14 | 200,000 boards (seed 20), about 74,800 payable; seed 21 later | life that a payment's mana abilities took from the rest of the cost |
| 9, 10 | merged: 500 games (seeds 500–504): 71,086 decisions, 3,928,404 things tried, 309,382 listed, of which the default choices completed 309,206; 5,776,384 objects recomputed | 2 faults of the check: assist, and "Activate only during your turn, before attackers are declared"; no layer difference |
| 14 | merged: 200,000 boards (seed 22), 75,275 payable | nothing. (What the review found, in the table above, needs mana abilities that cost mana, or costs and choices as a spell is cast that these boards don't have.) |
| 9, 10 | merged: the cards 10000–10249, 11000–11249, 12000–12249 and 13000–13249 (`--every-card --exact 100`): 2,000 games, 10,122 decisions, 634,646 things tried, 59,396 listed, of which the default choices completed 59,361; 749,800 objects recomputed | 2 bugs of the automatic payment: Treasures counted beside Quark, Humble Proprietor, and restricted mana left out for Simic Signet's cost; no layer difference |
| 11 | merged: every card, 60,562 abilities and 39,352 spells copied and resolved (555 left out) | nothing |
| 12 | merged: 20 games for each of properties 1–4 in each of the four kinds (`--seed 9000`) | nothing |
| 13 | merged: 100 games (seed 9), 21,946 decisions, 3,179,947 objects changed | nothing |
| 9, 10 | reviewed: 60 games (seed 800): 8,570 decisions, 484,522 things tried, 41,247 listed, of which the default choices completed 41,235; 704,940 objects recomputed | nothing |
| 9, 10 | reviewed: 60 games (seed 900): 8,689 decisions, 484,140 things tried, 37,386 listed, of which the default choices completed 37,382; 687,072 objects recomputed | the mana of delayed triggered abilities (two violations), and a fault of the check that the review had made |
| 9, 10 | reviewed, with those fixed: 120 games (seeds 950 and 1000): 17,291 decisions, 954,052 things tried, 75,047 listed, of which the default choices completed 75,023; 1,381,370 objects recomputed | nothing |
| 9, 10 | reviewed: the cards 14000–14099 and 17000–17099 (`--every-card --exact 100`): 400 games, 2,066 decisions, 130,654 things tried, 11,632 listed, all completed by the default choices; 157,856 objects recomputed | nothing |
| 14 | reviewed: 200,000 boards (seed 9500), on an eighth of them mana added as permanents are tapped, 77,063 payable | nothing. (With delayed and planes' abilities left out again, 37 violations on 10,000 boards of seed 9400, which hold otherwise.) |
| 14 | merged with engine-fixes-dec24-2: 200,000 boards (seed 31), 76,543 payable | nothing. (What the review found needs keywords and costs that these boards don't have.) |
| 9, 10 | merged with engine-fixes-dec24-2: 200 games (seeds 600 and 601): 28,413 decisions, 1,579,098 things tried, 123,731 listed, of which the default choices completed 123,660; 2,302,698 objects recomputed | a fault of the check: Dream Leash, whose target must be tapped as the spell is cast, was taken to be castable without one; no layer difference |
| 9, 10 | merged with engine-fixes-dec24-2: the cards 14000–14249, 21000–21249 and 28000–28249 (`--every-card --exact 100`): 1,500 games, 7,664 decisions, 486,712 things tried, 45,725 listed, of which the default choices completed 45,695; 587,700 objects recomputed | nothing |
| 11 | merged with engine-fixes-dec24-2: every card, 60,634 abilities and 39,370 spells copied and resolved (555 left out) | nothing |
| 12 | merged with engine-fixes-dec24-2: 10 games for each of properties 1–4 in each of the four kinds (`--seed 9100`) | nothing |
| 13 | merged with engine-fixes-dec24-2: 50 games (seed 11), 10,755 decisions, 1,513,904 objects changed | nothing |
| 14 | the review of that merge: 200,000 boards (seed 12000), 76,981 payable | a fault of the check, on five boards: with K'rrik, Son of Yawgmoth, a cost whose {B} is paid with life still includes a mana payment ("K'rrik's ability doesn't modify or reduce costs you pay"), so Pristine Talisman may be tapped for the life it gains (601.2g), which the engine does since that review. The check now asks for it too |
| 14 | the review of that merge, with that corrected: the same boards again, and 200,000 more (seed 12500), 76,588 payable | nothing |
| 9, 10 | the review of that merge: 60 games (seed 1200): 8,361 decisions, 453,940 things tried, 36,394 listed, of which the default choices completed 36,293; 657,390 objects recomputed | Timely Ward offered at instant speed with no commander to target (in the table, fixed); no layer difference |
| 14 | the review of that merge, on boards of its own with what the others leave out (mana abilities that cost mana, energy, counters, permanents or cards; convoke, improvise, delve, harmonize and assist; costs with other parts), each spell judged by trying every payment: 55,000 boards of the final code, 29,351 payable | the default X one too small on two of them, with more than five permanents to tap for it (a limit in the register, `default-numbers`). What such boards had found before is in the table |
| 9, 10 | the review of deep-review-dec25-2 (Dec 31), decks drawn from the 677 cards that permit casting, change what cards elsewhere are, or are cast in ways of their own (`--random-pool`): 80 games (seed 4): 11,407 decisions, 637,528 things tried, 50,537 listed, of which the default choices completed 50,511; 1,584,112 objects recomputed. Before that about 79 games (seed 3), stopped | with seed 4 two faults of the check, with seed 3 two (one of them the same) and the known gap about web-slinging with convoke (docs/agents/engine-gaps.md); no layer difference |
| 11 | the review of rulings-notes-4 (Jan 1), permanent spells and every way to cast a card now included: every card, 60,726 abilities and 189,563 spells copied and resolved (1,844 left out), 13 minutes | the offspring and compleated bugs (in the table above), and nothing with them fixed |

The reasons why things weren't listed in the every-card run, most frequent first: another
player's ability (904,936), not at sorcery speed (670,277), its permanent is tapped (363,414),
an ability that functions only on the battlefield (352,018), a way of casting the card doesn't
have (227,895), a land, which can't be cast (128,599), not enough mana (83,889). Those that
rest on the engine's own word (marked in the reasons file) were read against the cards' texts,
a few cards for each.

### Earlier runs

Latest runs (release build, 4-core machine), `--seed 10 --games 2000`: games cycle through
2, 2, 3 and 4 players with new random 60-card decks, up to 40 turns or 4,000 decisions.

| Property | Games | Held | Decisions | Violations | Time (CPU) |
|---|---|---|---|---|---|
| seat | 2,000 | 2,000 | 4,561,047 | 0 | 2,648 s |
| snapshot | 2,000 | 2,000 | 4,625,498 | 0 | 3,585 s |
| rollback | 2,000 | 2,000 | 2,431,653 (120,750 reversed actions checked) | 0 | 2,469 s |
| determinism | 2,000 | 2,000 | 4,625,498 | 0 | 4,126 s |
| replay | 2,000 | 1,990 + 10 slow | 1,455,369 requests | 0 | 14,799 s |

The replay run allowed 8,000 requests per game (now 4,000) and stopped ten games at the
two-minute limit (replays answer every request through JSON with whole observations, and
the random answerer, unlike the property agents, doesn't hold back from repeating
actions, so some games pile up effects and slow down). Checked again one by one with a
longer limit, nine of them held (five with up to 8,000 requests, four with up to 4,000); game 1178
was still going after 30 minutes, its requests ever slower — a slow game, not a
difference (`mtg-sim --properties --property replay --seed 10 --only 1178`). So 1,999 of
2,000 replays held and none differed. On the command line, a game against
`examples/random_client.py` recorded with `--transcript` replays with `--agent
1=replay:FILE` in a new process without a difference, and with another seed the first
request is reported as differing.

Earlier runs found the bugs above: seat symmetry 12 violations in 300 games (`--seed 3`)
and 4 in 2,000 (`--seed 10`), all fixed; snapshot and determinism flagged ability ids,
links, mana riders' ids and replacement keys drawn from the process-wide counter (now
compared up to renaming; the links of abilities resolving effects give are now numbered
per game in a range of their own and skip links still in use, so they can't equal another
link on the object, CR 607.5); rollback identity found the loop watch recording reversed
attempts, which it now ignores as bookkeeping. Rollback identity found no engine bug;
snapshot equivalence and determinism found one later, the loop watch's game states holding
those ids (in the table above).

After merging the card-tier work (sessions and `mtg-sim` decks now default to verified
cards; the property games keep using every fully supported card), 100 more games of each
property (`--seed 20`) held.

### Earlier runs of properties 5–8

Latest runs (release build, 4-core machine, `--jobs 3`):

| Property | Scope | Compared | Violations | Time (wall) |
|---|---|---|---|---|
| copies | all 31,181 cards of the pool | 173,906 copies (743 not made in the fixture) | 0 | 69 s (about 50 s of it compiling the cards) |
| copies-dynamic | all 31,181 cards (`--stride 1`): 24,043 permanents | 76,235 steps | 0 | 95 s |
| hidden | 400 games (`--seed 2`) | 88,177 decisions, 12,643,130 objects changed in the copies | 0 | 152 s |
| hidden | 2,000 games (`--seed 3`) | 442,369 decisions, 63,422,643 objects changed in the copies | 0 | 795 s |
| payment | 1,000,000 boards (`--seed 2`) and 200,000 (`--seed 1`) | 368,266 and 73,363 payable | 0 | 112 s and 22 s |
| damage | 200,000 combats (`--seed 2`), 2,948 skipped | 2,323,462 joint assignments | 0 | 190 s |

After merging the base branch again (Oct 22; the pool grew to 31,310 cards), every
property held once more: copies 174,616 copies (745 not made), copies-dynamic 24,139
permanents and 76,513 steps, 200,000 payment boards (`--seed 4`), 20,000 combats
(`--seed 4`, 238,301 assignments) and 200 hidden-information games (`--seed 4`, 43,237
decisions), all without a violation.

The first runs found the bugs above. The first full static copy run reported 328
mismatches on 54 cards: 2 bugs (the exceptions of Clone-like cards on copies that copied
nothing, 22 cards; Ixidron), and the rest the check's own mistakes, since fixed (a Clone
can't copy a God that isn't a creature; a card whose "as this enters" ability sets
characteristics makes its own choice; Jinnie Fay's replacement applied to the token copy
it controlled). The first full dynamic run reported 26 differences: the link bugs above
(Tyrannical Pitlord, Gelatinous Cube, Identity Thief, Parallel Thoughts, The Creation of
Avacyn, Smuggler's Buggy; Crypt Champion's difference went with them), the ante card,
and differences the rules call for (a double-faced card's copy that isn't double-faced
can't transform, so the check copies double-faced cards with tokens; a copy is a different
card once it leaves the battlefield — Elvish Eulogist counting itself in the graveyard,
dredge — so the comparison stops there). The payment check found the pain-land bug in
its first 20,000 boards (8 cases, all at 2 life); the damage check found the trample bug
as soon as banded tramplers were generated (5 in 400 combats); the hidden information
check found the command-zone ids at the start, the request ids, and Petty Larceny's cards
(1 game in 2,000); its own mistakes are fixed (cards revealed since they were drawn are
known; the cards of command-zone decks are numbered by position once shuffled).

`cargo test` runs samples: the static copy check on every 20th name of the pool (1,558
cards), the dynamic check on every 300th (104 cards), 300 payment boards, 60 combats, and
six hidden-information tests (four games, ids at the start in 19 setups, request ids). They
add about 11 s to `tests/properties` (33 s instead of 22 s in a debug build; the copy
checks compile their cards) and 6 s for `crates/mtg-api/tests/hidden_information.rs`.

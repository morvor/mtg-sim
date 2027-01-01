# Agent protocol

Programs outside the engine — a Python harness around a language model, a search or
learning agent, a game server — can play any seat of a game. At each decision the engine
sends the seat's agent what that player can see of the game, what happened since its
previous decision, and the **complete list of legal options**; the agent answers by
picking among them.

The protocol is implemented by the `mtg-api` crate. There are three ways to use it:

| | |
|---|---|
| Child process | `mtg-sim --agent 1=cmd:'python3 examples/random_client.py'`: the engine starts the program and speaks newline-delimited JSON on its stdin/stdout (one message per line, one answer per line). `ExternalAgent` / `mtg_api::spawn_external` in Rust. |
| Embedded, pull-style | `mtg_api::Session` runs a game on its own thread; `session.next()` returns the next `Request` of an external seat, `session.answer(seat, answer)` answers it. |
| In-process | `mtg_api::ProtocolAgent<T: Transport>` is an engine `Agent`; implement `Transport` to carry requests anywhere. |

`examples/random_client.py` is a minimal dependency-free client that plays random legal
options.

```sh
cargo run --release -p mtg-sim -- --games 5 \
    --agent 0=random --agent 1=cmd:'python3 examples/random_client.py' \
    --transcript /tmp/transcript.txt   # every line sent (>seat) and received (<seat)
cargo run --release -p mtg-sim -- --random-decks --games 20 \
    --agent 0=cmd:'python3 examples/random_client.py' \
    --agent 1=cmd:'python3 examples/random_client.py'
```

`--agent SEAT=KIND` takes `random` (the default), `passive` (lets the engine choose
everything) or `cmd:COMMAND` (run with `sh -c`; the seat number is in the environment
variable `MTG_AGENT_SEAT`). `--auto-pass` answers priority for external agents when they
can do nothing but pass (or activate mana abilities, or concede), which removes most
requests. External agents work with `--deck` and `--random-decks`.

## Which cards a game may use

Games served to agents use only **verified** cards by default: cards that pass every
check (every ability compiled, the Oracle round trip, every ability structure exercised
by a test, and a clean every-card sweep; see `docs/CARD_COVERAGE.md`). Each card's tier
(`unsupported` < `compiled` < `round-trip` < `verified`) and the checks it fails are in
`docs/verified-cards.tsv` (`mtg_engine::card_tiers`). A card the file doesn't list counts
as at most `compiled`, and a card that no longer compiles or round-trips drops at once.

* `mtg-sim`: `--cards verified|round-trip|compiled` sets the bar for `--deck` files
  (sideboards included) and the default deck (default `verified`). A deck with a card below the bar is rejected before
  the game starts (exit status 2), listing each such card and the checks it fails.
  `--random-decks` keeps every fully supported card unless given `--cards`.
* Rust: `ProtocolOptions::min_card_tier` (default `Tier::Verified`; `Tier::Compiled` lets
  in any fully supported card, `Tier::Unsupported` checks nothing). `Session::start`
  returns `Err(DeckError::BelowBar(..))` (per seat, each card with its tier and failed
  checks) instead of starting a game. `Session::start_with_sideboards` also takes each
  seat's sideboard (held to the same bar); `Session::start_with_tiers` takes another tier
  table. Cards added by `Session::start_with`'s `setup` closure aren't checked. `mtg_api::decks::parse_decklist` reads "4 Lightning Bolt" decklists and
  `mtg_api::decks::check_decks` checks decks against a bar.

```rust
let deck = mtg_api::decks::parse_decklist(&std::fs::read_to_string("deck.txt")?)?.main;
let options = ProtocolOptions { min_card_tier: Tier::Compiled, ..Default::default() };
let session = Session::start(GameConfig::default(), vec![deck.clone(), deck], seats, options)?;
```

The protocol's messages don't change: the bar is checked before the first request.

## Messages

Every message is one line of JSON. The engine sends two kinds of messages, told apart
by `type`:

* `"decision"`: a request. The agent must answer with exactly one line.
* `"game_over"`: the game ended. No answer; the engine then closes the agent's stdin, and
  the agent should exit.

Lines the agent writes must each be one answer. Anything the agent wants to log goes to
stderr (which the simulator passes through) or a file.

### Requests

The examples below are taken from a real game (`mtg-sim --seed 5` with the example
client on both seats), shortened where marked `…`.

```json
{
  "type": "decision",
  "version": 1,
  "id": 42,
  "seat": 1,
  "player": 1,
  "kind": "priority",
  "prompt": "You have priority: turn 3, P1's upkeep step; the stack is empty.",
  "answer": {"type": "choose_one"},
  "options": [
    {"index": 0, "text": "Pass priority", "action": {"type": "pass"}},
    {"index": 1, "text": "Cast Giant Growth #125 ({G})",
     "action": {"type": "cast", "card": 125, "method": "normal", "mana_cost": "{G}"}},
    {"index": 2, "text": "Activate mana ability of Forest #134: {T}: Add {G}.",
     "action": {"type": "mana_ability", "source": 134, "ability": 10}},
    {"index": 3, "text": "Activate mana ability of Llanowar Elves #136: {T}: Add {G}.",
     "action": {"type": "mana_ability", "source": 136, "ability": 5}},
    {"index": 4, "text": "Concede the game", "action": {"type": "concede"}}
  ],
  "events": [
    {"kind": "step", "text": "cleanup step of P0's turn", "players": [0]},
    {"kind": "turn", "text": "Turn 3 began (P1's turn)", "players": [1]},
    {"kind": "step", "text": "upkeep step of P1's turn", "players": [1]}
  ],
  "observation": {
    "viewer": 1, "turn": 3, "active_player": 1, "phase": "beginning", "step": "upkeep",
    "priority": 1,
    "players": [
      {"id": 0, "name": "Player 1", "life": 20, "hand_count": 6, "library_count": 52,
       "lands_played_this_turn": 0, "land_plays": 1, "max_hand_size": 7, "team": 0},
      {"id": 1, "name": "Player 2", "life": 20, "hand_count": 5,
       "hand": [
         {"id": 121, "zone": "hand", "owner": 1, "controller": 1, "name": "Lightning Bolt",
          "mana_cost": "{R}", "mana_value": 1, "colors": ["red"], "types": ["instant"],
          "text": "Lightning Bolt deals 3 damage to any target."},
         …
       ],
       "library_count": 53, "lands_played_this_turn": 0, "land_plays": 1,
       "max_hand_size": 7, "team": 1}
    ],
    "battlefield": [
      {"id": 136, "zone": "battlefield", "owner": 1, "controller": 1,
       "name": "Llanowar Elves", "mana_cost": "{G}", "mana_value": 1, "colors": ["green"],
       "types": ["creature"], "subtypes": ["Elf", "Druid"], "power": 1, "toughness": 1,
       "text": "{T}: Add {G}."},
      {"id": 138, "zone": "battlefield", "owner": 0, "controller": 0, "name": "Forest",
       "supertypes": ["basic"], "types": ["land"], "subtypes": ["Forest"],
       "text": "({T}: Add {G}.)", "tapped": true},
      …
    ]
  },
  "attempt": 0
}
```

| Field | Meaning |
|---|---|
| `type` | `"decision"` |
| `version` | Protocol version, currently `1` (see [Versioning](#versioning)). |
| `id` | Identifies the decision among this seat's decisions (increasing: the number of decisions asked of the seat so far, so it says nothing about the other players' decisions). Re-asks of the same decision keep the id. An answer may echo it. |
| `seat` | The seat whose agent is asked. |
| `player` | The player the decision is for: the seat itself, unless it controls another player (CR 724, e.g. Mindslaver). |
| `kind` | What is being decided (table below). |
| `prompt` | A readable question. |
| `source`, `source_name` | The spell, ability or permanent the decision is about, when there is one. |
| `answer` | The shape of the expected answer (below). |
| `options` | The legal options, each with its `index` (0, 1, …), a readable `text`, and structured fields. |
| `events` | What happened since this seat's previous request (below). |
| `observation` | What this seat can see of the game (below). |
| `error` | Present when the previous answer to this decision was rejected: why. |
| `attempt` | 0 the first time a decision is asked; 1, 2, … for re-asks after rejected answers. |

Fields that would be empty, false, zero or absent are omitted throughout.

### Decision kinds

| `kind` | Answer shape | Options |
|---|---|---|
| `priority` | `choose_one` | Every legal action (CR 117.1): pass (always option 0), each castable spell with each way of casting it, each land play, each activated ability, each mana ability, each special action, and conceding (always last). |
| `mulligan` | `yes_no` | yes = take a mulligan, no = keep (CR 103.5). |
| `put_on_bottom` | `choose_many` (exactly n) | Cards in hand (London mulligan). |
| `choose_modes` | `choose_many` | Only the modes that may be chosen (CR 700.2); with pawprints, each option has a `cost` and the spec a `budget` (CR 700.2i). When modes have costs (spree) and not every set of them could be paid for together, the spec lists the sets that could as `combinations` (CR 118.3, 700.2h). |
| `choose_x` | `number` | The value of X (CR 107.3), between the spec's `min` (1 when the text says "X can't be 0", CR 107.3a) and `max`. |
| `casting_method` | `choose_one` | Ways to cast a spell. |
| `optional_cost` | `yes_no`, or `number` for a cost that may be paid any number of times (multikicker) | Asked only if the cost can be paid with the rest of the spell's total cost (CR 118.3) and leaves it enough targets. A `number` goes from `min`, the fewest times it must be paid for the spell to be paid for ("costs {2} less to cast for each creature sacrificed this way"), up to `max`, the most times it can be paid (absent if there's no limit). |
| `targets` | `choose_many` | Legal targets for one target slot (CR 115). |
| `divide` | `divide` | Recipients of damage or counters divided as the spell is cast (CR 601.2d). |
| `yes_no` | `yes_no` | "You may …" |
| `choose` | `choose_many` | Players or objects to choose (sacrifice, discard, search, …). |
| `order` | `order` | Items to order (triggers, cards going to a library or graveyard). |
| `choose_option` | `choose_one` | Named choices (a color, a card type, …). |
| `choose_number` | `number` | |
| `name_card` | `text` | Any card name (CR 201.3). |
| `declare_attackers` | `choose_many` | One option per (creature, what it could attack); `group` is the creature, `group_max` 1 (CR 508.1). |
| `declare_blockers` | `choose_many` | One option per (blocker, attacker it could block); `group` is the blocker, `group_max` how many attackers it may block (CR 509.1). |
| `assign_combat_damage` | `assign_damage` | Recipients of a creature's combat damage with the `lethal` damage of each (CR 510.1). |
| `scry` | `split` (top / bottom) | The cards looked at (CR 701.22). |
| `surveil` | `split` (top / graveyard) | The cards looked at (CR 701.25). |
| `replacement` | `choose_one` | Replacement or prevention effects, to choose which applies first (CR 616.1). |
| `payment` | `choose_one` | Ways to pay a mana cost (CR 601.2g), each by what it costs ("1 damage from Caves of Koilos", "sacrifice Blood Pet"), the default first. Asked only if no way just taps permanents for mana (or spends the pool), and more than one is found. The options have `life` and `takes`. The engine then activates the mana abilities of the one chosen. |

### Options

Each option has `index` and `text`, and, depending on the decision:

* `action` (priority): `{"type": …}` with `type` one of `pass`, `play_land`, `cast`,
  `activate`, `mana_ability`, `special`, `concede`; `card` / `source` object ids;
  `ability` (the ability's id on that object); `method` for casts (`normal`, `free`,
  a keyword such as `flashback` or `evoke`, `face_down:morph`, `half:1` for one half of a
  split card, an Adventure or the back of a modal double-faced card,
  `alternative:<id>` for an alternative cost granted by an ability); `mana_cost`;
  `special` for special actions (`turn_face_up`, `suspend`, `foretell`, `plot`,
  `companion_to_hand`, `static`, `offer`, `roll_planar_die`, `other`).
* `entity`: the player (`{"player": 0}`) or object (`{"object": 42}`) the option is.
* `card`: for a card in a library or hand that the decision lets the player look at (a
  search, a scry, a card to discard): its characteristics, since the observation
  doesn't show it.
* `required` (attackers): choosing this option obeys an attack requirement ("attacks
  each combat if able", goad); a declaration must obey as many requirements as possible.
* `group`, `group_max`, `target` (attackers and blockers), `lethal` and `lethal_counting_later` (combat damage),
  `cost` (pawprint modes), `value` (yes/no).
* `life`, `takes` (payments): the life the payment costs (paid, lost or as damage), and the ids of
  the objects it sacrifices, exiles, discards, taps or untaps, or whose counters it removes or
  adds, and of those that stay tapped for a turn or are lost later for it: of several that are
  alike, one, and none where the player chooses among several afterwards.

Example (`declare_attackers`, from the same game):

```json
{"type": "decision", "version": 1, "id": 97, "seat": 1, "player": 1,
 "kind": "declare_attackers",
 "prompt": "Declare attackers: choose the attacking creatures and what each attacks (none to not attack). The declaration must obey attack requirements and restrictions (CR 508.1c-d).",
 "answer": {"type": "choose_many", "min": 0, "max": 2, "distinct": true},
 "options": [
   {"index": 0, "text": "Llanowar Elves #136 attacks P0", "group": 136, "group_max": 1,
    "target": {"player": 0}},
   {"index": 1, "text": "Llanowar Elves #145 attacks P0", "group": 145, "group_max": 1,
    "target": {"player": 0}}],
 "observation": {…}, "attempt": 0}
```

answered with `{"indices": [0, 1], "id": 97}`. A `targets` request:

```json
{"type": "decision", "version": 1, "id": 43, "seat": 1, "player": 1, "kind": "targets",
 "prompt": "Choose 1 target(s): target creature", "source": 141,
 "source_name": "Giant Growth #141",
 "answer": {"type": "choose_many", "min": 1, "max": 1, "distinct": true},
 "options": [
   {"index": 0, "text": "Llanowar Elves #136", "entity": {"object": 136}},
   {"index": 1, "text": "Llanowar Elves #140", "entity": {"object": 140}}],
 "observation": {…}, "attempt": 0}
```

answered with `{"indices": [1], "id": 43}`. Combat damage:

```json
{"type": "decision", "version": 1, "id": 593, "seat": 1, "player": 1,
 "kind": "assign_combat_damage", "prompt": "Assign 6 combat damage dealt by Craw Wurm #202.",
 "source": 202, "source_name": "Craw Wurm #202",
 "answer": {"type": "assign_damage", "total": 6, "trample": false},
 "options": [
   {"index": 0, "text": "Hill Giant #206", "entity": {"object": 206}, "lethal": 3},
   {"index": 1, "text": "Grizzly Bears #229", "entity": {"object": 229}, "lethal": 2}],
 "observation": {…}, "attempt": 0}
```

answered with `{"numbers": [4, 2], "id": 593}`.

### Answers

An answer is one JSON object with exactly one answer field (any other JSON value, an
array included, is invalid). `id` is optional; when present it must be the request's `id`. `"type": "answer"` may be included, and so may
`"version": 1` (see [Versioning](#versioning)). Any other field makes the answer invalid
(so that a misspelt field, `"indice"`, isn't silently ignored).

| `answer.type` | Answer | Rules |
|---|---|---|
| `choose_one` | `{"index": 3}` | A valid option index. |
| `choose_many` (`min`, `max`, `distinct`, `budget`?, `combinations`?) | `{"indices": [0, 2]}` | Between `min` and `max` indices; each at most once if `distinct`; at most `group_max` options of a group; option `cost`s totalling at most `budget`; with `combinations`, one of those sets of indices (choosing others is an illegal casting, which is reversed, CR 734.1). |
| `order` | `{"indices": [2, 0, 1]}` | A permutation of all option indices, first first. |
| `number` (`min`, `max`?) | `{"number": 2}` | `min` ≤ n ≤ `max` (no upper bound if `max` is absent). |
| `divide` (`total`, `min_each`) | `{"numbers": [2, 1]}` | One number per option, each ≥ `min_each`, adding up to `total`. |
| `assign_damage` (`total`, `trample`) | `{"numbers": [4, 2]}` | One number per option, ≥ 0, adding up to `total`. With `trample`, nothing to the options after the blocking creatures (those with `lethal`, in order) until each blocking creature has its `lethal` damage, and nothing to a planeswalker's controller until the planeswalker has its `lethal` (CR 702.19b–c). When other attackers assign their damage after this one, options may also carry `lethal_counting_later`: the lower minimums if those attackers assign all they can to the same creatures and planeswalker. An answer that meets only those is legal, but the total assignment is checked once every attacker's damage is assigned (CR 510.1e); if a blocking creature isn't assigned lethal damage in total, all the attackers' damage is assigned again (new requests), and then only `lethal` counts. |
| `yes_no` | `{"bool": true}` | `{"index": 0}` (no) and `{"index": 1}` (yes) work too. |
| `split` (`first`, `second`) | `{"split": [[1], [0, 2]]}` | Every option index in exactly one of the two lists; the first list is the top of the library from the top down, the second the bottom (scry) or graveyard (surveil), in order. |
| `text` (`what: "card_name"`) | `{"text": "Lightning Bolt"}` | The exact name of a card. |
| any | `{"default": true}` | Let the engine choose its default (pass priority, keep a hand, no attackers, the first legal targets, …). |

### Exactness

The options are complete and exact: every listed option can be taken and nothing else
is accepted.

* **Priority**: the engine's own legality checks produce the list, and each action is
  then tried on a copy of the game (with the engine's default choices, then the cheapest
  ones: X = 0, no optional costs, as few targets as allowed; then a few random ones) so
  that only actions that can really be completed are listed (CR 734: an action that
  can't be completed would otherwise be reversed). This search is a heuristic: an action
  that can be completed only with an unusual combination of choices may be missed. Mana abilities (CR 117.1d) and
  conceding (CR 104.3a) are listed too. Pass is always option 0.
* Choices made while taking an action (targets, modes, X, costs) are their own requests.
  If an agent's choices make the action impossible to complete (e.g. an X too large to
  pay for), the action is reversed (CR 734.1) and the agent gets priority again: a new
  `priority` request.
* **Attackers and blockers**: any subset of the options obeying the group limits is
  well-formed, but the declaration as a whole must also obey the requirements and
  restrictions (CR 508.1c–d, 509.1b–c: "attacks each combat if able", menace, "can't
  attack alone", …) and its costs must be payable. The engine checks this with its own
  rules code and rejects an illegal declaration with the reason, e.g.
  `"Skittering Precursor #155 can't be blocked except by 2 or more creatures"`.

## Invalid answers

An answer that can't be parsed, has the wrong shape, an index out of range, too many or
too few choices, or breaks a rule is rejected: the same request is sent again (same
`id`) with `error` set and `attempt` increased, for example

```json
{"type": "decision", "version": 1, "id": 100, "seat": 0, "kind": "declare_blockers", …,
 "error": "Skittering Precursor #155 can't be blocked except by 2 or more creatures",
 "attempt": 1}
```

After 3 rejected answers (configurable: `ProtocolOptions::max_retries`) the engine's
default answer is used and the game goes on. If the agent closes its output or exits,
the engine answers every later decision of that seat with its defaults. The same goes
for an agent process that doesn't answer in time, when a timeout is set
(`ChildTransport::set_timeout`; none by default): it is stopped. (Stopping kills the
process the engine started: an agent started through `sh -c` should `exec` its program,
or the shell is stopped instead and the agent only sees its input close.) An answer line
that isn't UTF-8, or is longer than 16 MiB (`ChildTransport::spawn_command_with` sets the
limit), is an invalid answer like any other.

## Events

`events` lists what happened since the seat's previous request, oldest first, each with
`kind`, a readable `text`, and the `players` and `objects` involved. Kinds include
`turn`, `step`, `cast`, `activate`, `trigger`, `resolve`, `counter`, `zone_change`,
`draw`, `discard`, `mill`, `land`, `token`, `damage`, `damage_prevented`, `life`,
`counters`, `attack`, `block`, `sacrifice`, `destroy`, `reveal`, `search`, `shuffle`,
`control`, `transform`, `face_up`, `face_down`, `attach`, `phase`, `die`, `coin`,
`day_night`, `designation`, `game` and `other`. For example:

```json
{"kind": "damage", "text": "Craw Wurm #202 dealt 4 combat damage to Hill Giant #206",
 "objects": [202]}
```

The feed is produced from the engine's events (`Game::event_feed`, turned on by
`mtg_api::prepare_game`, which the simulator and `Session` call). Events are described
from the seat's point of view: "P1 drew a card" for the opponent's draw, the card's
name for one's own.

## Observation

`observation` is what the seat's player can see:

* `turn`, `active_player`, `phase` (`beginning`, `precombat_main`, `combat`,
  `postcombat_main`, `ending`), `step` (`untap`, `upkeep`, `draw`, `precombat_main`,
  `beginning_of_combat`, `declare_attackers`, `declare_blockers`,
  `first_strike_damage`, `combat_damage`, `end_of_combat`, `postcombat_main`, `end`,
  `cleanup`), `priority`, `day_night`, `turn_order_reversed` (present and `true` once
  the game's turn order has been reversed, Aeon Engine), `monarch`, `initiative`, `result`.
* `players`: for each player `life`, `poison` and the other player `counters`,
  `mana_pool` (by type: `W`, `U`, `B`, `R`, `G`, `C`), `hand_count` and the `hand` cards
  the viewer may see, `library_count` and `library_known` (pairs of position from the
  top and card: a revealed top card, or the top card the viewer may look at),
  `graveyard` (top first), `exile` and `command` (objects the player owns), `companion`
  (the one they revealed, while it's outside the game),
  `lands_played_this_turn`, `land_plays` (4294967295 when the number is unbounded:
  Fastbond's "any number of lands"), `max_hand_size`, `team`, designations
  (`monarch`, `initiative`, `citys_blessing`, `speed`, `ring_tempted`, `ring_bearer`,
  `dungeons_completed`, `venture`), `commander_damage`, `has_lost`, `has_won`.
* `battlefield`: every permanent with its **current** characteristics (after all
  continuous effects, CR 613; a phased-out one's are those it phased out with): `id`,
  `owner`, `controller`, `name`, `mana_cost`, `mana_value`, `colors`, `supertypes`,
  `types`, `subtypes`, `power`, `toughness`, `loyalty`, `defense`, `keywords`, `text`
  (Oracle text), `granted` (abilities its text doesn't show, given by effects),
  `counters`, `tapped`, `flipped`, `transformed`, `phased_out`, `face_down`, `damage`,
  `summoning_sick`, `attached_to`, `attachments`, `token`, `combat` (`attacking` whom,
  `blocked`, `blockers`; `blocking` which attackers), and `choices` (what each player
  chose for it, "P1 chose war").
* `stack`: top first; each with `id`, `kind` (`spell`, `activated_ability`,
  `triggered_ability`), `controller`, `name`, `source`, `text`, chosen `modes`, `x`,
  `targets` (one list per target slot) and `target_names`, `notes_mana` for an ability that
  notes the mana spent on it, and for spells `card`.

Object ids are the engine's: an object that changes zones becomes a new object with a
new id (CR 400.7).

### Hidden information

The observation, the options and the events only contain what the seat's player may
see:

* Libraries: only their size; no player may look at a library or know its order
  (CR 401.2), except a revealed top card, or the top card its owner may look at
  (CR 401.5).
* Hands: an opponent's hand shows only its size (CR 402.3), unless cards in it are
  revealed or the viewer may look at them (cards revealed by an effect, "play with your
  hand revealed", teammates in some multiplayer variants).
* Face-down permanents and spells: everyone sees a face-down 2/2 creature with no name
  (CR 708.2); their controller also sees `face_down_card`, what it really is (CR 708.5).
* Face-down exiled cards: listed without identity, unless the viewer may look at them
  (CR 406.3).
* Secret choices ("secretly choose an opponent", "each player secretly chooses a
  number"): until they're revealed, a permanent's `choices` show other players only
  that the choice was made ("P1 chose secretly"); the player who made it sees it, and
  so does a player controlling them.
* A player controlling another player sees what that player can see (CR 724.4).
* Cards hidden from the viewer have no id in options and events ("a hidden card").
  Cards in a library or hand that a decision offers as options (searching, scrying,
  choosing a card to discard) are the ones the player is looking at, and are named.

Prompts and option texts that come from the engine (trigger descriptions to order, the
names of replacement effects) describe objects the player can see. They say what the answer
decides in the words of the cards ("You may sacrifice an artifact or creature. If you do,
draw two cards."), never in the engine's own notation. The wording isn't part of the
protocol and may change: decide from `kind`, `options` and the structured fields.

The **omniscient view** (`mtg_api::observe(&game, None)`) shows everything, including
every library in order and every face-down card, for logging and debugging.

## Game over

```json
{"type": "game_over", "version": 1, "seat": 0, "result": {"win": [1]}, "turns": 29,
 "observation": {…}}
```

`result` is `{"win": [players]}`, `"draw"`, or `null` if the game was stopped. The
observation is the seat's final view.

## Using the Rust API

```rust
use mtg_api::{JsonAnswer, ProtocolOptions, Seat, Session};
use mtg_engine::{GameConfig, PlayerId};

let mut session = Session::start(GameConfig::default(), decks,
    vec![Seat::External, Seat::Agent(Box::new(mtg_engine::agents::RandomAgent::new(1)))],
    ProtocolOptions::default())
    .expect("every card verified");  // or lower ProtocolOptions::min_card_tier
while let Some(request) = session.next() {
    // request.options, request.observation, request.events, request.error ...
    session.answer(PlayerId(request.seat), JsonAnswer::index(0)).unwrap();
}
println!("{:?}", session.result());
```

`Session::start` checks the setup before starting a game: one seat per deck, at least
one and at most 255 players, and a configured starting player or first-turn chooser that
is in the game (`DeckError::Setup` otherwise); `parse_decklist` refuses counts above
10,000 copies (`DeckError::BadCount`) and decklists of more than 10,000 cards in all
(`DeckError::TooManyCards`). Answering when no decision is pending, for another
seat, or after the game is over is a `SessionError`. If the engine fails during the game
(an internal error), `session.next()` returns `None`, `session.result()` is `None`, and
`session.failure()` says what went wrong.

`session.answer_json(seat, line)` takes a line of JSON. `ProtocolOptions` sets the lowest
card tier the decks may hold (`min_card_tier`, see above), the retry count
(`max_retries`), `auto_pass`, whether requests carry the observation and events,
and which extra priority options to list (`present.priority`: `verify`,
`mana_abilities`, `concede`). `mtg_api::prepare(&game, seat, player, &decision, id,
&options)` turns any engine `Decision` into a request and `Prepared::convert` checks an
answer and converts it into the engine's `Answer`.

## Versioning

Current version: **1**

The version is the constant `PROTOCOL_VERSION` in `crates/mtg-api/src/request.rs`
(exported as `mtg_api::PROTOCOL_VERSION`); the versions whose answers the engine accepts
are `SUPPORTED_ANSWER_VERSIONS` beside it. `crates/mtg-api/tests/protocol_v1.rs` checks
that the constant is the one stated here.

### What changes the version

The version is a single number, increased only by a **breaking** change. A
**compatible** change keeps the version, and is listed in the changelog below.

Compatible (no new version):

* adding a field to a message, an option, an observation or an event (a field may be
  absent when empty; see "Fields that would be empty … are omitted");
* adding a decision `kind`, an event `kind`, an action `type`, a `special` action, an
  answer type, or a new value of any other string field;
* accepting more answers than before (a new optional answer field, a new way of writing
  an answer, a relaxed check).

Breaking (a new version):

* removing or renaming a field, or changing its type, unit or meaning;
* rejecting an answer the current version accepts, or making an optional answer field
  required;
* changing the framing (one JSON object per line, UTF-8), what an option index or an
  `id` refers to, or the fixed positions (pass is option 0 and conceding the last
  option at priority).

### Clients

* Ignore fields you don't know, and answer `{"default": true}` to a decision `kind` or an
  answer type you don't know (the engine then makes its default choice).
* Treat unknown values of string fields (event kinds, steps, action types, …) as opaque.
* Check `version` on each message. The engine only ever sends the version it speaks. A
  client that sees a version it wasn't written for should stop (exit, logging why on
  stderr) rather than guess: a new version means something it relies on may have
  changed. A message without `version` isn't one this engine sent.
* Answers need no version. An answer may carry `"version": N` to say which version it
  was written for; the engine rejects an answer whose version it doesn't accept (an
  invalid answer: the decision is asked again with an `error` naming the engine's
  version, then the engine's default is used), and reads an answer without one as the
  current version.
* Don't add fields of your own to answers: unknown answer fields are rejected. Log to
  stderr instead.

### Deprecation

A breaking change is made in steps:

1. The new form is added beside the old one (a compatible change), and this document
   marks the old form **deprecated**, naming the version that will remove it.
2. When the version increases, the engine keeps accepting answers written for the
   previous version (both are in `SUPPORTED_ANSWER_VERSIONS`) for at least one more
   release of the protocol; requests carry the new version only.
3. The version 1 corpus (`crates/mtg-api/tests/protocol-v1/`: answers in every shape,
   the examples of this document, a request of every decision kind) keeps passing until
   version 1 answers stop being accepted; a new version gets a corpus of its own. Never
   edit a saved message of a corpus to make its test pass: the failure is the breaking
   change the test is there to catch.

### Changelog

| Version | Date | Changes |
|---|---|---|
| 1 | 2026-12 | The protocol as documented here. Compatible additions since it was first published are recorded below. |

Compatible additions to version 1:

* 2026-12-11: answers may carry `"version": 1` (before, any field but the answer fields,
  `id` and `type` was rejected); an agent process may be given a timeout; answer lines
  that aren't UTF-8 or are too long are invalid answers (they closed the connection,
  or had no limit).
* 2026-12-11 (a fix, not a change of the protocol): an answer that isn't a JSON object
  is invalid, as this document always said. A JSON array used to be read as the answer
  fields in the order of the engine's Rust struct (`[null, null, 0]` was
  `{"index": 0}` until `version` was added, then a version 0), which no client could
  rely on.
* 2026-12-23: a repeatable `optional_cost` carries a `max` (it had none), and an optional
  cost that can't be paid with the rest of the spell's cost, or that would leave the spell
  too few targets, isn't asked about; nor is a mode whose cost can't be paid offered
  (spree, tiered); the `max` of `choose`, `targets` and `choose_modes` is what can be
  chosen together (cards with different names, targets with different controllers, a total
  mana value, modes that can be paid for together; it could be more); a question asked for
  each of several objects or players names the one it's about.
* 2026-12-23: `choose_modes` may list the sets of modes that can be paid for together as
  `combinations`; `targets` offers only the targets, and numbers of them, that a spell whose
  cost depends on them can be paid for with, and `choose_x` counts the reductions that
  targets still to be chosen can give; which cards to discard isn't asked for "discards all
  nonland cards"; "you may pay {1}{G} any number of times" is one
  `choose_number` (it was a yes-or-no question and another for each payment).
* 2026-12-23: the `min` of a repeatable `optional_cost` can be more than 0 (it was always 0).
* 2026-12-23: a hybrid symbol of a spell's or ability's cost whose half changes its total
  cost once cost reductions apply (CR 601.2b, 601.2f) is asked about (`choose_option`,
  "How will you pay {2/U}?") as the spell or ability is proposed, before its targets; any
  other hybrid symbol is asked about as the cost is paid, as before.
* 2026-12-24: `targets` asks for one target at least where an object that must be chosen
  as a target can be one (a Flagbearer, CR 601.2c): it lists such objects first, and only
  targets that leave it possible to choose one (where only one target can be chosen, or
  they must go together, "controlled by the same player"); of several targets chosen
  without one, the engine replaces one. A spell that only a mana ability with exert in its
  cost could pay for is offered once the player has activated that ability
  (`mana_ability`). Jeweled Amulet's `choose_option` (which type of mana it notes) comes as
  its ability is activated, no longer as it resolves.
* 2026-12-25: `choose`, `choose_number` and `divide` aren't asked when only one answer is
  possible (all the candidates must be chosen and their order doesn't matter; the least and the
  greatest number are the same; all of it goes to one recipient, or each gets the least it
  can), as other questions weren't already: the engine does what the answer would be. Targets
  and modes are asked for all the same. "Up to" and "you may" choices are asked with one
  candidate too, and so are choices in which the order of what's chosen matters (`order`, or a
  `choose` whose prompt says so).
* 2026-12-25: Ice Cauldron's `choose_option` (which mana paid an increase of its activation
  cost) comes as its ability is activated too, and the ability on the stack carries
  `notes_mana`, the types of the mana it will note (`["G", "G"]`), as Jeweled Amulet's does.
* 2026-12-25: a player's view has their revealed `companion` while it's outside the game.
  The cards revealed as a creature explores, for ripple, learn and Spatial Merging, and as
  a companion come as events (they weren't told to anybody). Cards revealed from an
  opening hand stay among the `hand` cards everybody sees until the first turn begins, a
  spliced card until the spell leaves the stack. The event of a choice made in secret and
  then revealed (Goblin Game) says what was chosen; it named only the player and the card.
  Objects chosen in secret (Call to the Void) are named as objects are elsewhere ("P0
  chose Hill Giant #7"), in that event and in `choices`, and all of them. A player
  controlling another player sees what that player chose in secret. A choice of two things
  (Greymond, Avacyn's Stalwart) is shown whole, not by its first alone, and one that found
  nothing to choose as "nothing".
* 2026-12-30: a new `kind`, `payment`, with the option fields `life` and `takes`: which mana
  abilities pay a cost where every way to pay costs something besides tapping permanents for
  mana. The engine chose by itself before. By default (`{"default": true}`) it takes the first
  option, the one that costs least: what's made for its mana (a Treasure) before damage and life
  the player survives, those before anything else sacrificed, exiled or discarded, and damage
  that kills the player last (register `automatic-mana-payment`).

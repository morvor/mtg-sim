# nversion-replacement-2: our replacement pipeline against the clean-room reference

DRAFT (in progress). Item: docs/agents/items/nversion-replacement-2.md. Branch
`wip/nversion-replacement-2`.

## What was built

- **Extraction** (`crates/mtg-engine/src/replace_log.rs`, opt-in): `MTG_REPLACE_LOG=<dir>` or
  `replace_log::capture` logs every event offered to the pipeline (`Game::replace` and its
  three variants) with the snapshot the reference needs (players: life, counters, library
  top first, cards drawn in their draw step, "can't win"; every permanent, the cards in
  hands, the top of each library and the objects the event and the effects name, with
  characteristics now and, for an entering permanent, as it would exist on the battlefield;
  the active player and step), the effects that exist (static replacement abilities with
  their source, controller, timestamp, text and AST; resolved replacement effects with uses
  and shields; "can't" effects), each step of the pipeline (the effects of the class chosen
  among, CR 616.1a–e, the chooser, the pick, whether the player was asked, an optional effect
  declined), the decisions made, and the events that came out. Batches of simultaneous
  events (`move_objects`, `deal_damage_batch`, `create_tokens`, `create_tokens_in_groups`)
  share an id; the events that follow from a batch in the same action are its followups —
  those before its own events are performed (payments and sacrifices of "as enters" costs)
  are marked `pre` — and an `after` record holds the game afterwards with every object the
  batch's events named and the objects they became (CR 400.7). Pipeline calls made while a
  replacement applies (its own instructions) are `nested`, with the simultaneous batch each
  belongs to.
  Core edits are hook calls only: `replacement.rs` (the four entry points, one call per
  pipeline step, one for a declined optional effect), `game.rs` (`ask`: the decision;
  `Game::new`: drop what a game that panicked left open), `actions.rs` (four batch sites),
  `lib.rs`. Off, each hook is a thread-local flag check plus a `OnceLock` read; nothing the
  engine does depends on the log (the whole engine test suite passes with it on).
- **Harness** (`crates/mtg-replace-compare`, README there; `scripts/replace_compare.sh` runs
  all sources): translation of a batch into the reference's `Input` (`translate.rs`), the
  effects translated per card (`corpus.rs`: the ~45 cards the reference's tests model — Rest
  in Peace, Leyline of the Void, Anafenza, Kalitas, Containment Priest, Doubling Season,
  Hardened Scales, Vizier of Remedies, Furnace of Rath, Torbran, Gisela, Worship, Fortune
  Thief, Pariah, Soul-Scar Mage, Spelunking, Essence of the Wild, Land Equilibrium,
  Laboratory Maniac, Notion Thief, Underrealm Lich, Thought Reflection, Progenitus,
  Solemnity, Melira, Clone, Phyrexian Metamorph, Heart of Yavimaya, Lotus Vale, Mox Diamond,
  Sheltered Valley, Breeding Pool, Stuffy Doll, Black Vise, Thunder-Thrash Elder — and the
  resolved effects of Fog, Circle of Protection: Red, Mending Hands and the five Words), plus
  a generic translation of an entering permanent's own "~ enters tapped"; replay of our
  choices by value (`compare.rs`: each reference decision takes the first compatible choice
  of ours — effect, yes/no with its chooser, objects, players, colors, targets, the order of
  damage a shield applies to — and the run is repeated until stable); comparison of the
  events (multisets of normalized events: zone changes with destination and enter status —
  tapped, counters, controller, copy, back face —, damage, life gained and lost, counters,
  draws, tokens entering, wins and losses), of the simultaneous groups in order, of the
  choices among effects (chooser and options), of the other decisions either side asked and
  the other didn't, and of life totals afterwards.
- **Sources**: `scenarios` (TestGame scenarios from real cards: the reference's own test
  inputs that can be built with real cards, and its debatable readings), `logs <dir>` over
  our engine's test suite run with the log on, and over `mtg-sim` games (random decks, with
  `--min-applied 2`; and a corpus deck, `crates/mtg-replace-compare/decks/corpus.txt`).

## Counts

(to fill)

## Disagreements and triage

(to fill)

## Debatable readings

(to fill)

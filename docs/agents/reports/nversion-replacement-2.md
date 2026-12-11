# nversion-replacement-2: our replacement pipeline against the clean-room reference

DRAFT (in progress). Item: docs/agents/items/nversion-replacement-2.md.

## What was built

- **Extraction** (`crates/mtg-engine/src/replace_log.rs`, opt-in): `MTG_REPLACE_LOG=<dir>` or
  `replace_log::capture` logs every event offered to the pipeline with the snapshot the
  reference needs, the effects that exist, each step of the pipeline (candidates, chooser,
  pick, asked, declined), the decisions, and the results; simultaneous batches
  (`move_objects`, `deal_damage_batch`, `create_tokens`), their followups (payments and
  sacrifices before the batch is performed, damage results, riders after it) and nested
  batches inside a replacement are marked. Core edits: hook calls only (replacement.rs:
  the four entry points and one per pipeline step; game.rs `ask`; actions.rs three batch
  sites); off, each is a thread-local flag check.
- **Harness** (`crates/mtg-replace-compare`, README there): translation of records into the
  reference's `Input` (per-card corpus of the reference's ~45 cards, resolved effects of
  Fog / Circle of Protection: Red / Mending Hands / the Words, a generic "enters tapped"),
  replay of our choices by value, comparison of events, simultaneity, decisions and life
  afterwards. Sources: `scenarios` (TestGame scenarios from real cards mirroring the
  reference's tests and readings), `logs <dir>` (our engine's tests, mtg-sim games).

## Counts

(to fill)

## Disagreements and triage

(to fill)

## Debatable readings

(to fill)

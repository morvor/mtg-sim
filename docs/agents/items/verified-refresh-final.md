# verified-refresh-final: the final measurement on the finished code

WHY: docs/agents/finish-line-plan.md, criteria C4, C6 and C11 and phase C item C2. The
committed coverage reports were measured on code from October and early November; several
engine areas have changed since. Done is measured on the final code, with nothing else pending.

Status (coordinator, Dec 10): cleared to run. Every phase A and B item and the whole mutation-2
round have landed (the last, multiplayer/range.rs, at 15b6fb5e; register-sweep-6 at cb2192611),
and no other session runs. The 60 provisional register entries wait on the user; when the user
answers them, a follow-up item applies the answers and the affected checks are re-run then (this
run is not held for them). property-tests-3 is parked by the user, so measure only the properties
that exist. range.rs's register passages and its unfixed "put into [a zone] from anywhere" finding
(docs/MUTATION.md) are left to a later item: don't take them up here.

Run it only when the coordinator says no engine change is in flight (every phase A and B item
landed). Routine. It needs the machine to itself for about four hours: tell the coordinator the
hours, and run nothing else heavy alongside (CLAUDE.md: 4 cores, 15 GB; an out-of-memory
restart kills every agent).

## Steps (CLAUDE.md "Regenerate docs/verified-cards.tsv", in full)

```sh
export CARGO_BUILD_JOBS=2
rm -rf target/structlog && MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 0 --count 8500 --report target/every-card-0.tsv
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 8500 --count 8500 --report target/every-card-1.tsv
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 17000 --count 8500 --report target/every-card-2.tsv
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 25500 --count 8500 --report target/every-card-3.tsv
cat target/every-card-[0123].tsv > target/every-card.tsv
cargo run --release -p mtg-tools -- verified --logs target/structlog --report target/every-card.tsv --write
cargo run --release -p mtg-tools -- card-coverage --write docs/CARD_COVERAGE.md
cargo run --release -p mtg-tools -- structure-coverage --write docs/STRUCTURE_COVERAGE.md
cargo run --release -p mtg-tools -- roundtrip --write docs/ROUNDTRIP.md
cargo run --release -p mtg-tools -- cr-coverage --write docs/CR_COVERAGE.md
cargo run --release -p mtg-tools -- rulings-coverage --write docs/RULINGS_COVERAGE.md
```

Then the properties and the fuzz, at the sizes docs/PROPERTIES.md records as the latest runs
(properties 1–4 at `--games 2000`; copies and copies-dynamic over every card; hidden 400 games;
payment 200,000 boards; damage 20,000 combats; the property-tests-3 properties at their stated
sizes), and `--random-decks --games 10000`. Every failure the sweep or a property reports is a
bug: fix it (a regression test citing the rule), then re-run the affected chunk or property.

Record the results in docs/EVERY_CARD.md ("Latest full sweep": pool, games, failures, cards cast,
abilities used, and the `--random-decks` result, which no document records today; the Nov 5
sweep of 32,656 cards was never written up there, so this one must be), docs/PROPERTIES.md
("Results") and the standard update, with the commit measured and the date.

DONE when the five reports and the tier file are regenerated from one commit, every property
holds, the sweep and the random-deck fuzz report no panic, hang or violation, and the
finish-line criteria table (docs/agents/finish-line-plan.md §1.2) has a "final" column filled
in from these runs.

## Result (Dec 10)

Done. Full sweep at d03c61d (32,675 cards, 65,350 games; failures: only Charismatic
Conqueror's 2 slow games); three engine bugs fixed with reviewed regression tests (a land
its own replacement puts onto the battlefield wasn't played; a face-down exiled land was
played face down; a choice that must go together was completed in seat order), two new
provisional register entries (`land-play-replaced-by-its-own-instead-is-played`,
`together-choice-completed-by-the-player`); the 589 cards the fixes touch re-swept at
1fe71c3; tier file and the five reports from 1fe71c3; every property holds (seat after the
fix); 20,004 random-deck games clean. Write-ups: docs/EVERY_CARD.md ("Latest full sweep"),
docs/PROPERTIES.md ("Final runs"), the "Final (Dec 10)" column of finish-line-plan §1.2.

## Remaining (found by this item's review, Dec 10; older engine issues, not fixed here)

- **Land Equilibrium's sacrifice can come too early.** Riders that run after a replacement
  ("puts that land onto the battlefield, then sacrifices a land of their choice") are kept in
  one game-wide queue. With Land Equilibrium applied before Heart of Yavimaya's own
  replacement, the move made by Heart's Forest sacrifice runs the queue and does Land
  Equilibrium's sacrifice before Heart enters. A core replacement-pipeline change (every such
  rider uses it): its own work item.
  **Fixed (gaps-fixes-6, Dec 10, landing commit: see the reviewer's)**: each rider belongs to the
  event it modifies (`Game::rider_scope`); tests `tests/cr/r614_006_rider_belongs_to_its_event.rs`.
- **Lightstall Inquisitor + Heart of Yavimaya:** "Each land played this way enters tapped"
  travels with the land play's own move, which Heart's replacement discards, so Heart enters
  untapped. That is one legal ordering under CR 616.1 and 614.5 (the tapped effect first),
  but the engine never offers the other order (the permission term isn't a replacement the
  player can order).
  **Fixed (gaps-fixes-6, Dec 10, landing commit: see the reviewer's)**: the term is a replacement
  effect the player orders (CR 614.1d, 616.1; register `land-played-this-way-enters-tapped-is-ordered`,
  provisional); tests `tests/cr/r616_001_land_played_this_way_enters_tapped.rs`.
- **Cost of a face-down land:** a land's play cost is computed while the card is still face
  down, though CR 406.3a turns it face up before it's announced. Only Glade of the Pump Spells
  (legal in no format) has such a cost.
- **Together choices** (from the review of 749c39f): completing a group stops if the search
  runs out of its 10,000-step budget, which no real card reaches (only Fabrication Foundry's
  exact total could, with 20 or more artifacts); a Default answer to the first question still
  takes candidates in the caller's order (the property agent never answers Default there);
  targets that must go together are still filled in by the engine in APNAP order rather than
  re-asked (listed as an alternative in `together-choice-completed-by-the-player`).
  **The Default answer fixed (gaps-fixes-6, Dec 10, landing commit: see the reviewer's)**: the first
  question lists the candidates in APNAP order (`target_groups::order_together_candidates`); tests
  `tests/cr/r702_024a_together_choice_default_in_apnap_order.rs`. The step budget and the
  engine-filled together targets are left as they are (no real card reaches the budget; the
  targets are an alternative in the register entry, for the user).
- **For the user** (register `land-play-replaced-by-its-own-instead-is-played`, provisional,
  "Not decided here"): a land played that its own replacement puts into the graveyard counts
  as the turn's land play but announces no land play (no "plays a land" trigger), while a land
  played into Containment Priest's exile announces one.

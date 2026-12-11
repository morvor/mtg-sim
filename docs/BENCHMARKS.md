# Benchmarks

Criterion benchmarks of the engine, in `crates/mtg-engine/benches/`:

| Binary | Benchmark | What it measures |
|---|---|---|
| `engine` | `game/random_game_seed_7` | A whole two-player game (`Game::new` + `Game::run`) between `RandomAgent`s, seed 7, two fixed 40-card decks of verified cards (red burn and creatures, green creatures). |
| `engine` | `recompute/layered_board_43_permanents` | `Game::recompute()` on 43 permanents under layered statics: anthems (Glorious Anthem, Honor of the Pure, Crusade, Bad Moon), lords (Goblin King, Elvish Archdruid), ability grants (Akroma's Memorial, Archetype of Courage, Concordant Crossroads), type and color changes (Mycosynth Lattice, Blood Moon, Conspiracy, Painter's Servant, Darksteel Forge, Kormus Bell), Humility, characteristic-defining P/T (Tarmogoyf). |
| `engine` | `mana/can_pay_hybrid_cost_24_sources` | The payment solver (`Game::can_pay_cost`): `{4}{W/U}{W/U}{R/G}{G}{G}{W}` from 19 lands (basics, duals, painlands, City of Brass, Ancient Tomb) and 5 mana creatures (Birds of Paradise, Elvish Archdruid, elves). |
| `engine` | `mana/can_pay_unpayable_cost_24_sources` | The same board and a cost it can't pay (`{10}{U}{U}{U}{B}{B}`): the solver's exhaustive case. |
| `engine` | `mana/pay_hybrid_cost_24_sources` | Paying the hybrid cost (`Game::pay_cost`: choosing and activating the mana abilities), on a clone of the game. |
| `engine` | `combat/damage_10_attackers_16_blockers` | Both combat damage steps, with their state-based actions and triggers (`Game::run_until` the end of combat step), from a cloned game in the declare blockers step: 10 attackers with first strike, trample, deathtouch and flying, 16 blockers, seven attackers blocked by two or three creatures. |
| `card_pool` | `card_pool/load_oracle_cards` | Loading `data/oracle_cards.jsonl.gz` (`mtg_data::scryfall::CardDatabase::load`). |
| `card_pool` | `card_pool/compile_32159_cards` | Compiling every card the coverage reports count (playable paper cards legal somewhere) from its Scryfall data (`CardDef::from_scryfall`: the Oracle compiler). |

`card_pool` is slow (about 5 minutes) and has a binary of its own, so `--bench engine`
stays quick (about a minute).

## Baseline

Machine: a 4-core cloud VM (`nproc` 4, Intel Xeon @ 2.10 GHz, 15 GB), rustc 1.97.0
(2026-07-07), commit `9c57242` (branch `wip/ci-1`; the engine as of `4855ad9`), the
bench profile (release), other builds idle. Median of the samples, the 95% confidence interval of the median, and the
median absolute deviation of the samples, as criterion reports them
(`target/criterion/<group>/<bench>/ci1/estimates.json`).

| Benchmark | Median | 95% CI of the median | MAD | Samples |
|---|---:|---:|---:|---:|
| `game/random_game_seed_7` | 143.6 ms | 142.3 – 146.0 ms | 3.51 ms | 20 |
| `recompute/layered_board_43_permanents` | 1.41 ms | 1.28 – 1.53 ms | 221 µs | 100 |
| `mana/can_pay_hybrid_cost_24_sources` | 418 µs | 411 – 422 µs | 45 µs | 100 |
| `mana/can_pay_unpayable_cost_24_sources` | 379 µs | 378 – 381 µs | 6.7 µs | 100 |
| `mana/pay_hybrid_cost_24_sources` | 1.87 ms | 1.86 – 1.89 ms | 65 µs | 100 |
| `combat/damage_10_attackers_16_blockers` | 1.70 ms | 1.68 – 1.72 ms | 118 µs | 100 |
| `card_pool/load_oracle_cards` | 746 ms | 723 – 749 ms | 5.7 ms | 10 |
| `card_pool/compile_32159_cards` | 26.6 s | 26.4 – 26.7 s | 150 ms | 10 |

The machine is shared cloud hardware: expect a few percent of noise between runs, more
for the sub-millisecond benchmarks. The random game is the game the current engine plays
from seed 7: a change to the engine's rules or to `RandomAgent` can change the game
itself (more or fewer turns), not only its speed; compare it across such changes with
care.

## Running and comparing

```sh
export CARGO_BUILD_JOBS=2
cargo bench -p mtg-engine --bench engine                       # all engine benchmarks (~1 min)
cargo bench -p mtg-engine --bench engine -- recompute          # one group (a filter)
cargo bench -p mtg-engine --bench card_pool                    # load + compile the pool (~5 min)

# Before a change: record a named baseline.
cargo bench -p mtg-engine --bench engine -- --save-baseline before
# After it: compare against that baseline (criterion prints the change and whether it's
# significant).
cargo bench -p mtg-engine --bench engine -- --baseline before
# Quicker, noisier runs while iterating:
cargo bench -p mtg-engine --bench engine -- --warm-up-time 1 --measurement-time 2
```

Baselines live in `target/criterion/`, on the machine that ran them: compare runs of the
same machine only. When a change moves a number on purpose, update the table above with
the commit.

## In CI

The benchmarks are compiled on every push (`cargo build --workspace --all-targets` in
`.github/workflows/ci.yml`), so they can't rot, but not run: GitHub's shared runners are
too noisy for timings to be compared between runs. Run them locally, before and after a
change, on the same machine.

# Benchmarks

Criterion benchmarks of the engine, in `crates/mtg-engine/benches/`:

| Binary | Benchmark | What it measures |
|---|---|---|
| `engine` | `game/random_game_seed_7` | A whole two-player game (`Game::new` + `Game::run`) between `RandomAgent`s, seed 7, two fixed 40-card decks of verified cards (red burn and creatures, green creatures). |
| `engine` | `recompute/layered_board_43_permanents` | `Game::recompute()` on 43 permanents under layered statics: anthems (Glorious Anthem, Honor of the Pure, Crusade, Bad Moon), lords (Goblin King, Elvish Archdruid), ability grants (Akroma's Memorial, Archetype of Courage, Concordant Crossroads), type and color changes (Mycosynth Lattice, Blood Moon, Conspiracy, Painter's Servant, Darksteel Forge, Kormus Bell), Humility, characteristic-defining P/T (Tarmogoyf). |
| `engine` | `recompute/64_phoenix_fleet_airships` | `Game::recompute()` on 64 copies of a permanent whose type depends on how many of them there are ("As long as you control eight or more permanents named Phoenix Fleet Airship, this Vehicle is an artifact creature."): 64 effects in layer 4, none depending on another (CR 613.8a). |
| `engine` | `mana/can_pay_hybrid_cost_24_sources` | The payment solver (`Game::can_pay_cost`): `{4}{W/U}{W/U}{R/G}{G}{G}{W}` from 19 lands (basics, duals, painlands, City of Brass, Ancient Tomb) and 5 mana creatures (Birds of Paradise, Elvish Archdruid, elves). |
| `engine` | `mana/can_pay_unpayable_cost_24_sources` | The same board and a cost it can't pay (`{10}{U}{U}{U}{B}{B}`): the solver's exhaustive case. |
| `engine` | `mana/pay_hybrid_cost_24_sources` | Paying the hybrid cost (`Game::pay_cost`: choosing and activating the mana abilities), on a clone of the game. |
| `engine` | `combat/damage_10_attackers_16_blockers` | Both combat damage steps, with their state-based actions and triggers (`Game::run_until` the end of combat step), from a cloned game in the declare blockers step: 10 attackers with first strike, trample, deathtouch and flying, 16 blockers, seven attackers blocked by two or three creatures. |
| `engine` | `legal_actions/main_phase` | `Game::legal_actions` in a main phase: six lands and six creatures and enchantments a side, a hand of eight cards, some of which can't be cast. |
| `engine` | `legal_actions/main_phase_zones_read` | The same with Tarmogoyf, Maro, Nighthowler and Wight of Precinct Six about, which read hands and graveyards: a card that seems impossible to cast is looked at again with the card gone from its zone (`card_gone.rs`, CR 601.2a, 601.2c). |
| `engine` | `tokens/<81, 243, 729, 2187>_at_once` | One Treasure created among four to seven Academy Manufactors, which make 3ⁿ tokens of it (`Game::resolve_top` and `Game::settle`), on a clone of the game. |
| `card_pool` | `card_pool/load_oracle_cards` | Loading `data/oracle_cards.jsonl.gz` (`mtg_data::scryfall::CardDatabase::load`). |
| `card_pool` | `card_pool/compile_32159_cards` | Compiling every card the coverage reports count (playable paper cards legal somewhere) from its Scryfall data (`CardDef::from_scryfall`: the Oracle compiler). |

`card_pool` is slow (about 5 minutes) and has a binary of its own, so `--bench engine`
stays quick (about a minute).

## Baseline

Machine: a 4-core cloud VM (`nproc` 4, 15 GB), rustc 1.97.0 (2026-07-07), the bench profile
(release), other builds idle. Item layers-perf-1 (Dec 12): its engine without the
development branch merged in (`f066e060` with its last commit `92f72fc3` applied; the layer system's candidate effects gathered again
only for the objects an effect was applied to, dependency footprints memoized, keyword keys
memoized; the payment planner's triggered-mana changes). Median of the samples, the 95%
confidence interval of the median, and the median absolute deviation of the samples, as
criterion reports them (`target/criterion/<group>/<bench>/new/estimates.json`); the base
column is the engine before the item (`39ce7dbb`), its bench binary run just before on the same
machine (`--save-baseline`), since this VM's speed drifts by 20–30% between restarts: compare
runs made back to back only.

| Benchmark | Median | 95% CI of the median | MAD | Samples | Base (`39ce7dbb`), median |
|---|---:|---:|---:|---:|---:|
| `game/random_game_seed_7` | 162.9 ms | 159.3 – 164.1 ms | 5.00 ms | 20 | 161.1 ms |
| `recompute/layered_board_43_permanents` | 1.48 ms | 1.46 – 1.49 ms | 46.7 µs | 100 | 1.76 ms |
| `mana/can_pay_hybrid_cost_24_sources` | 434 µs | 431 – 437 µs | 17.3 µs | 100 | 471 µs |
| `mana/can_pay_unpayable_cost_24_sources` | 427 µs | 425 – 429 µs | 11.0 µs | 100 | 412 µs |
| `mana/pay_hybrid_cost_24_sources` | 2.07 ms | 2.04 – 2.09 ms | 107 µs | 100 | 1.98 ms |
| `combat/damage_10_attackers_16_blockers` | 2.00 ms | 1.98 – 2.02 ms | 107 µs | 100 | 1.81 ms |
| `card_pool/load_oracle_cards` | 746 ms | 723 – 749 ms | 5.7 ms | 10 | (not rerun: commit `9c57242`) |
| `card_pool/compile_32159_cards` | 26.6 s | 26.4 – 26.7 s | 150 ms | 10 | (not rerun: commit `9c57242`) |

`recompute` is 16% faster (criterion: −18 to −15%). The others are within this VM's run-to-run
noise: three more alternating runs of `combat` (each binary first in turn) gave −0.1 to +5%,
−1.5 to +2.8% and −1.5 to +2.3% for the base against the item's engine, and instruction counts
(`valgrind --tool=callgrind`, deterministic) agree: the item's engine runs `combat`'s characteristic
computations in 16% fewer instructions (2.20 billion against 2.62 for the same 3,599
computations), and 20 default-deck games (`mtg-sim --games 20 --seed 9`) in 19.16 billion
instructions against 19.17. The gains are on boards with many continuous effects, which these
benchmarks hardly have: the item's two slow games are 8.3 times faster (`mtg-sim --properties
--property replay --seed 1 --only 83 --players 4 --max-turns 40`: 604 s to 73 s) and 8% fewer
instructions (a rare-mechanics random-deck game); see docs/agents/items/layers-perf-1.md.
Before the item, the table was measured at commit `9c57242` (`game` 143.6 ms, `recompute` 1.41 ms,
`mana` 418 / 379 µs and 1.87 ms, `combat` 1.70 ms) on a faster day of the VM.

`recompute/64_phoenix_fleet_airships` was added later (item engine-fixes-dec23-5, Dec 23; the machine
otherwise shared): median 1.02 ms (95% CI 1.019 – 1.023 ms, MAD 8 µs, 100 samples), against 32 ms
before the item, timed once by hand when the slowness was found. The time grew with about the cube of
the number of copies (0.1, 4.5 and 32 ms for 8, 32 and 64) as each pair of effects was compared by
applying one on trial; effects that plainly don't depend on each other no longer are
(`layer_independence.rs`). `layered_board_43_permanents` measured 1.24 ms in the same run.

Item engine-fixes-dec24-2 (Dec 25; another build running beside it): working out a board of hundreds
of copies no longer takes time growing with their cube where their effects can't change what each
other look at (Primal Vigor's two sweep games, stopped as hangs before, end in seconds). The
benchmarks have few such effects: layered board 1.06 and 1.42 ms in two runs, airships 1.11 and
1.20 ms; `mana`, which the item doesn't touch, 0.59 / 0.62 ms and 3.22 ms in the same run, so the
machine was about a third slower than for the table.

Its second part (Dec 25; the machine as busy) changes what the payment planner searches for, and on
these boards not the time it takes: `mana` 0.62 / 0.60 ms and 2.70 ms, layered board 1.06 ms.

Item engine-fixes-dec25-1 (Dec 31; the machine shared, other builds running beside every run; each
comparison within one build with a temporary switch, removed since, the ways run in turn, two or
three rounds) measured two things.

*Looking again at a card that seems impossible to cast, with the card gone from its zone*
(rulings-oct26-1), by the CPU time spent in the check and its share of the game's: without it, as
it was (a copy of the game for each such card if anything in play named a hand, graveyard or
library), and as it is now (only if something bearing on casting reads the very zone the card is
in, and one copy for all the cards of a position).

| Games | As it was | Now |
|---|---:|---:|
| 60 with the default decks (18,311 cards looked at again) | 6 ms of 7.6 s (0.1%), no copies | 8 ms of 8.6 s (0.1%), no copies |
| 100 with random verified decks, seed 1 (45,250) | 1.34 – 1.38 s of 40 s (3.4%), 3,865 copies | 0.28 – 0.33 s of 41 – 45 s (0.7%), 758 taken out, 427 of them on a copy at hand |
| 40 with random decks of 178 creatures that read hands or graveyards (8,055) | 3.28 – 3.37 s of 52 – 54 s (6.3%), 6,553 copies | 0.58 s of 50 s (1.2%), 1,532 taken out, 1,013 on a copy at hand |

The games were the same with and without the check, which seldom finds anything (its review: two
spells castable after all in 40 games with decks of 577 cards that read those zones in any way).
Its review has what reads a zone from the stack, and cards in exile, count too, and ran the 100 random
games again (with other decks: the pool of verified cards had changed): 36,822 cards looked at again,
886 taken out. That was before turing-machine-1 (landed the same day), since when the zones a replaced
move names (Rest in Peace) don't count as read any more.
`legal_actions/main_phase` has nothing to look at again: 1.13 – 1.31 ms in all three ways.
`main_phase_zones_read`: 1.11 – 1.20 ms without the check, 2.14 – 2.56 ms as it was (1.9 – 2.3 times
as long), 1.96 – 2.03 ms now (1.7 – 1.8 times).

*Many tokens at once.* Tokens that are alike are worked out once (`alike_tokens.rs`), and the
abilities that may trigger are listed once for events between which nothing happens, so the time grows
with the number of tokens and no longer with its square. Medians:

| Tokens | Before | Now |
|---|---:|---:|
| 81 | 9.3 ms | 1.7 ms |
| 243 | 41 ms | 4.4 ms |
| 729 | 235 ms | 14 ms |
| 2,187 | 1.62 s | 48 ms |
| 6,561 | (not run) | 175 ms |
| 16,384 (the most one creation makes) | (not run) | 540 ms |

Item mana-payment-question (Dec 31; nothing beside it): what a payment costs is worked out anew, and
others are planned only where every one costs more than tapped permanents, which none here does:
`mana` 440 / 415 µs and 2.34 ms, layered board 0.90 ms, airships 0.92 ms, combat 2.16 ms, the game
198 ms (last measured on Dec 12). After its review (Jan 1; nothing beside it, the machine restarted
since): `mana` 575 / 605 µs and 3.03 ms, layered board 1.00 ms, airships 0.98 ms, combat 2.62 ms, the
game 250 ms. Combat is a fifth slower too, which the item doesn't touch, and `mana` stands to the
layered board as on Dec 25; what the item asks about each mana source (the harm it does, and what
comes later of it) is about 7% of the instructions of planning a payment here (`callgrind`).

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

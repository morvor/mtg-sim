# arena-logs-1: MTG Arena game logs as a source of truth — find them, assess them, prototype a replay comparison

WHY (user, Dec 10): "MTG Arena (as close to an official source of truth outside of the rules as we have) also contain
log files of games. We should try to find repositories of these to compare whether we get the same results." Arena's
client log (Player.log, with detailed logging on) records the game rules engine's messages (GRE to client:
GameStateMessage with objects, zones, players, life, counters, annotations such as damage dealt, zone transfers,
triggers), so a recorded game can in principle be replayed in our engine and its states compared.

## 1. Find sources (research; report every source with its license/terms)
- Public repositories or datasets with raw Arena logs or GRE message dumps: GitHub repositories of log parsers and
  trackers (17lands' client, MTGA log tools, deck trackers) often include sample logs or fixtures; 17lands public
  datasets (check what their "replay" data contains and its license); research datasets; forum/Discord-posted logs.
- For each: what it records (full GRE state per message? actions only? per-turn summaries?), how many games, which
  formats/sets, date range, license or terms of use, and whether we may store it. Commit only what the license
  allows; otherwise keep raw data out of the repository (`/data/cache/` is git-ignored) and commit derived findings.
- Note Arena's own deviations: Arena implements some cards differently (digital-only cards, rebalanced "A-" cards,
  auto-passing, its own shortcuts); those are out of scope (docs/DEFERRED.md) or need mapping, not bugs.
If network access to a source is blocked by the environment, stop and report the host; never work around it.

## 2. Assess feasibility
Can a logged game be mapped onto our engine: deck lists and opening hands, the library order as revealed, every
player decision (mulligans, casts, targets, modes, attacks, blocks, damage assignment, ordering of triggers, choices),
random results (shuffles, coin flips, dice)? Identify which games/segments are fully determined by the log.

## 3. Prototype (if 2 says feasible)
A `crates/mtg-tools` command that parses a log, builds the start state in our engine (TestGame or the API session),
feeds the logged decisions through a scripted agent, and compares our state with Arena's after each action:
life, zones, counters, power/toughness, tapped status, controller, attacking/blocking. Run it on a handful of real
games (Standard or Limited, non-digital cards). Every divergence: our bug (fix if small, regression test on the real
cards citing the rule), Arena's own deviation (record), or a mapping gap (prototype limitation).

Report (docs/agents/reports/arena-logs-1.md): sources found with licenses, feasibility, prototype results, and a plan
and size for a larger corpus run. Effort high; any finding classified as an engine bug reviewed at max. Parallel
sessions: several. Merge the branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

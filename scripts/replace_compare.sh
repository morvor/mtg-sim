#!/usr/bin/env bash
# Compares our replacement pipeline with the clean-room reference over all its sources
# (crates/mtg-replace-compare/README.md) and prints the counts. Heavy: it runs the engine's
# whole test suite with the replacement log on (about as long as `cargo test -p
# mtg-engine`) and a few hundred mtg-sim games. Usage: scripts/replace_compare.sh [GAMES]
# With REPLACE_COMPARE_TESTS_LOG=DIR, the engine tests aren't run: the log a test run already
# wrote to DIR (with MTG_REPLACE_LOG=DIR) is compared instead. The weekly CI job does this, so
# one run of the test suite records both this log and the combat snapshots (docs/CI.md).
# Each game source's mtg-sim report is kept in target/replace-compare/NAME-games.txt. Every
# source plays all its games: the payment solver's search that hung the corpus-biased source
# on "Spend only white mana on X" is polynomial now (mana-solver-x-color-hang). Should a game
# still make no decision for 60 s (mtg-sim's --timeout), that ends its mtg-sim run with
# status 2 (a bug to report): the games played before it are still compared, and its HANG
# line is printed.
# REPLACE_COMPARE_SIM_TIMEOUT (seconds, default 3600) bounds each mtg-sim run besides.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
GAMES="${1:-300}"
OUT=target/replace-compare
rm -rf "$OUT" && mkdir -p "$OUT"
cargo build --release -q -p mtg-replace-compare -p mtg-sim
BIN=target/release/mtg-replace-compare
# `sim NAME ARGS...`: mtg-sim ARGS with the replacement log on, in $OUT/log-NAME.
sim() {
    local name="$1"
    shift
    local status=0
    MTG_REPLACE_LOG="$PWD/$OUT/log-$name" timeout "${REPLACE_COMPARE_SIM_TIMEOUT:-3600}" \
        target/release/mtg-sim "$@" >"$OUT/$name-games.txt" 2>&1 || status=$?
    if [ "$status" != 0 ]; then
        echo "(mtg-sim exited with status $status: see $OUT/$name-games.txt)"
        grep -E "^(HANG|PANIC|SLOW|RULES):" "$OUT/$name-games.txt" | head -5 || true
    fi
}
echo "== scenarios"
"$BIN" scenarios | tee "$OUT/scenarios.txt" | tail -20
echo "== engine tests"
TESTS_LOG="${REPLACE_COMPARE_TESTS_LOG:-}"
if [ -z "$TESTS_LOG" ]; then
    TESTS_LOG="$PWD/$OUT/log-tests"
    MTG_REPLACE_LOG="$TESTS_LOG" cargo test -q -p mtg-engine >/dev/null 2>&1 || echo "(some engine tests failed)"
fi
"$BIN" logs "$TESTS_LOG" | tee "$OUT/tests.txt" | tail -40
if [ -z "${REPLACE_COMPARE_TESTS_LOG:-}" ]; then rm -rf "$TESTS_LOG"; fi
echo "== damage on random boards"
# (Other boards every day; the output names them.)
FROM=$(($(date +%Y%m%d) * 100000))
"$BIN" damage "$FROM" 20000 | tee "$OUT/damage.txt" | tail -40
ORDERS=same
"$BIN" damage "$FROM" 20000 --orders | tee "$OUT/damage-orders.txt" | tail -40 || ORDERS=different
echo "== random decks"
sim sim --random-decks --games "$GAMES"
"$BIN" logs "$OUT/log-sim" --min-applied 2 | tee "$OUT/sim.txt" | tail -40
rm -rf "$OUT/log-sim"
echo "== corpus-biased random decks"
# Random decks whose spells are all cards with a replacement or prevention effect.
"$BIN" pool "$OUT/pool.txt"
sim pool --random-decks --random-pool "$OUT/pool.txt" --games "$GAMES"
"$BIN" logs "$OUT/log-pool" | tee "$OUT/pool-decks.txt" | tail -40
rm -rf "$OUT/log-pool"
echo "== corpus decks"
DECK=crates/mtg-replace-compare/decks/corpus.txt
sim corpus --deck "$DECK" --deck "$DECK" --cards compiled --games "$GAMES"
"$BIN" logs "$OUT/log-corpus" | tee "$OUT/corpus.txt" | tail -40
rm -rf "$OUT/log-corpus"
# Exit 1 when a source has a disagreement no registered reading explains (to triage),
# or when damage dealt in another order comes to something else.
if [ "$ORDERS" = different ] || grep -h "disagreements:" "$OUT"/scenarios.txt "$OUT"/tests.txt "$OUT"/damage.txt "$OUT"/sim.txt "$OUT"/pool-decks.txt "$OUT"/corpus.txt | grep -qv ", 0 to triage"; then
    echo "disagreements to triage: see $OUT/*.txt"
    exit 1
fi

#!/usr/bin/env bash
# Compares our replacement pipeline with the clean-room reference over all three sources
# (crates/mtg-replace-compare/README.md) and prints the counts. Heavy: it runs the engine's
# whole test suite with the replacement log on (about as long as `cargo test -p
# mtg-engine`) and a few hundred mtg-sim games. Usage: scripts/replace_compare.sh [GAMES]
# With REPLACE_COMPARE_TESTS_LOG=DIR, the engine tests aren't run: the log a test run already
# wrote to DIR (with MTG_REPLACE_LOG=DIR) is compared instead. The weekly CI job does this, so
# one run of the test suite records both this log and the combat snapshots (docs/CI.md).
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
GAMES="${1:-300}"
OUT=target/replace-compare
rm -rf "$OUT" && mkdir -p "$OUT"
cargo build --release -q -p mtg-replace-compare -p mtg-sim
BIN=target/release/mtg-replace-compare
echo "== scenarios"
"$BIN" scenarios | tee "$OUT/scenarios.txt" | tail -20
echo "== engine tests"
TESTS_LOG="${REPLACE_COMPARE_TESTS_LOG:-}"
if [ -z "$TESTS_LOG" ]; then
    TESTS_LOG="$PWD/$OUT/log-tests"
    MTG_REPLACE_LOG="$TESTS_LOG" cargo test -q -p mtg-engine >/dev/null 2>&1 || echo "(some engine tests failed)"
fi
"$BIN" logs "$TESTS_LOG" | tee "$OUT/tests.txt" | tail -40
echo "== random decks"
MTG_REPLACE_LOG="$PWD/$OUT/log-sim" target/release/mtg-sim --random-decks --games "$GAMES" >/dev/null 2>&1 || echo "(mtg-sim reported failures)"
"$BIN" logs "$OUT/log-sim" --min-applied 2 | tee "$OUT/sim.txt" | tail -40
echo "== corpus decks"
DECK=crates/mtg-replace-compare/decks/corpus.txt
MTG_REPLACE_LOG="$PWD/$OUT/log-corpus" target/release/mtg-sim --deck "$DECK" --deck "$DECK" --cards compiled --games "$GAMES" >/dev/null 2>&1 || echo "(mtg-sim reported failures)"
"$BIN" logs "$OUT/log-corpus" | tee "$OUT/corpus.txt" | tail -40
# Exit 1 when a source has a disagreement no registered reading explains (to triage).
if grep -h "disagreements:" "$OUT"/scenarios.txt "$OUT"/tests.txt "$OUT"/sim.txt "$OUT"/corpus.txt | grep -qv ", 0 to triage"; then
    echo "disagreements to triage: see $OUT/*.txt"
    exit 1
fi

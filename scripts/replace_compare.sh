#!/usr/bin/env bash
# Compares our replacement pipeline with the clean-room reference over all its sources
# (crates/mtg-replace-compare/README.md) and prints the counts. Heavy: it runs the engine's
# whole test suite with the replacement log on (about as long as `cargo test -p
# mtg-engine`) and a few hundred mtg-sim games. Usage: scripts/replace_compare.sh [GAMES]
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
MTG_REPLACE_LOG="$PWD/$OUT/log-tests" cargo test -q -p mtg-engine >/dev/null 2>&1 || echo "(some engine tests failed)"
"$BIN" logs "$OUT/log-tests" | tee "$OUT/tests.txt" | tail -40
rm -rf "$OUT/log-tests"
echo "== random decks"
MTG_REPLACE_LOG="$PWD/$OUT/log-sim" target/release/mtg-sim --random-decks --games "$GAMES" >/dev/null 2>&1 || echo "(mtg-sim reported failures)"
"$BIN" logs "$OUT/log-sim" --min-applied 2 | tee "$OUT/sim.txt" | tail -40
rm -rf "$OUT/log-sim"
echo "== corpus-biased random decks"
# Random decks whose spells are all cards with a replacement or prevention effect.
"$BIN" pool "$OUT/pool.txt"
MTG_REPLACE_LOG="$PWD/$OUT/log-pool" target/release/mtg-sim --random-decks --random-pool "$OUT/pool.txt" --games "$GAMES" >/dev/null 2>&1 || echo "(mtg-sim reported failures)"
"$BIN" logs "$OUT/log-pool" | tee "$OUT/pool-decks.txt" | tail -40
rm -rf "$OUT/log-pool"
echo "== corpus decks"
DECK=crates/mtg-replace-compare/decks/corpus.txt
MTG_REPLACE_LOG="$PWD/$OUT/log-corpus" target/release/mtg-sim --deck "$DECK" --deck "$DECK" --cards compiled --games "$GAMES" >/dev/null 2>&1 || echo "(mtg-sim reported failures)"
"$BIN" logs "$OUT/log-corpus" | tee "$OUT/corpus.txt" | tail -40
rm -rf "$OUT/log-corpus"
# Exit 1 when a source has a disagreement no registered reading explains (to triage).
if grep -h "disagreements:" "$OUT"/scenarios.txt "$OUT"/tests.txt "$OUT"/sim.txt "$OUT"/pool-decks.txt "$OUT"/corpus.txt | grep -qv ", 0 to triage"; then
    echo "disagreements to triage: see $OUT/*.txt"
    exit 1
fi

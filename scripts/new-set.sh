#!/usr/bin/env bash
# The new-card-set pipeline (docs/NEW_SET.md): refresh the Scryfall data and the
# Comprehensive Rules, then report what changed for the engine: card tiers before and
# after, the new cards by tier (after an every-card sweep of just those cards), new CR
# rules without tests, removed rules still cited. The report is target/new-set/REPORT.md.
#
#   scripts/new-set.sh                 # download everything into data/, then report
#   scripts/new-set.sh --offline       # the files in data/ were replaced by hand: report
#
# Options:
#   --offline, --skip-download  Don't download; use the data files as they are (the
#                               manifests' sizes and hashes are refreshed).
#   --force                     Download into a data directory with uncommitted changes
#                               (they're overwritten; without it the script stops).
#   --no-cr                     Don't download the CR (keep the current one).
#   --cr-url URL                The CR text to download (default: the newest .txt link
#                               on https://magic.wizards.com/en/rules).
#   --data-dir DIR              Where the new data is (and downloads go); default data/.
#                               Anything else is passed to the tools as MTG_DATA_DIR.
#   --base REV                  The git revision with the previous data and reports
#                               (default HEAD).
#   --prev-data DIR             Take the previous oracle_cards.jsonl.gz and
#                               comprehensive-rules.txt from DIR instead of --base.
#   --logs DIR                  The structure log for `mtg-tools verified` (default
#                               target/structlog; made with the test suite if missing).
#   --threads N                 Threads of the every-card sweep (default 3).
#   --no-sweep                  Skip the sweep of the new cards (their tiers stop below
#                               verified).
#   --out DIR                   Report directory (default target/new-set). Relative paths
#                               are relative to the current directory.
# Exit codes: 0 report written, 2 usage, 3 download failed, 4 a build or tool failed.
set -uo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
OFFLINE=0 FORCE=0 CR=1 CR_URL="" DATA="$ROOT/data" BASE=HEAD PREV="" LOGS="$ROOT/target/structlog"
THREADS=3 SWEEP=1 OUT="$ROOT/target/new-set"
usage() { sed -n '2,/^# Exit codes/p' "$0" | sed 's/^# \{0,1\}//'; exit 2; }
# An option's value ($2 of "$@" at the option), or a usage error if it has none.
value() { [[ $# -ge 2 && -n "$2" ]] || { echo "$1 needs a value"; exit 2; }; }
# A path made absolute against the current directory (it may not exist yet).
abs() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
while [[ $# -gt 0 ]]; do
  case "$1" in
    --offline|--skip-download) OFFLINE=1 ;;
    --force) FORCE=1 ;;
    --no-cr) CR=0 ;;
    --cr-url) value "$@"; CR_URL=$2; shift ;;
    --data-dir) value "$@"; DATA=$(cd "$2" && pwd) || exit 2; shift ;;
    --base) value "$@"; BASE=$2; shift ;;
    --prev-data) value "$@"; PREV=$(cd "$2" && pwd) || exit 2; shift ;;
    --logs) value "$@"; LOGS=$(abs "$2"); shift ;;
    --threads) value "$@"; THREADS=$2; shift ;;
    --no-sweep) SWEEP=0 ;;
    --out) value "$@"; OUT=$(abs "$2"); shift ;;
    -h|--help) usage ;;
    *) echo "unknown option $1"; usage ;;
  esac
  shift
done
cd "$ROOT" || exit 2
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
mkdir -p "$OUT/prev" || exit 2
OUT=$(cd "$OUT" && pwd)
PY="python3 -I $ROOT/scripts/new_set.py"
step() { echo; echo "== $*"; }
fail() { echo "FAILED: $*"; exit 4; }

# The tools read the data from MTG_DATA_DIR when it isn't the repository's data/.
if [[ "$DATA" != "$ROOT/data" ]]; then export MTG_DATA_DIR="$DATA"; fi

step "previous data (${PREV:-git $BASE})"
if [[ -n "$PREV" ]]; then
  cp "$PREV/oracle_cards.jsonl.gz" "$PREV/comprehensive-rules.txt" "$OUT/prev/" || exit 2
else
  git show "$BASE:data/oracle_cards.jsonl.gz" > "$OUT/prev/oracle_cards.jsonl.gz" || exit 2
  git show "$BASE:data/comprehensive-rules.txt" > "$OUT/prev/comprehensive-rules.txt" || exit 2
fi
git show "$BASE:docs/verified-cards.tsv" > "$OUT/prev/verified-cards.tsv" || exit 2

if [[ $OFFLINE == 0 ]]; then
  # The data files are tracked: changes not committed yet would be lost.
  if [[ $FORCE == 0 && -n "$(git status --porcelain -- "$DATA" 2>/dev/null)" ]]; then
    echo "ERROR: $DATA has uncommitted changes, which the download would overwrite:"
    git status --short -- "$DATA"
    echo "commit or stash them, report on them as they are with --offline, or pass --force."
    exit 2
  fi
  # Downloads go to $OUT/download first; data/ is only written once every file is in.
  step "downloading the Scryfall bulk data into $DATA"
  $PY download-scryfall "$DATA" "$OUT/download" || { echo "download failed"; exit 3; }
  if [[ $CR == 1 ]]; then
    step "downloading the Comprehensive Rules"
    $PY download-cr "$DATA" "$OUT/download" ${CR_URL:+"$CR_URL"} || { echo "download failed"; exit 3; }
  fi
else
  step "offline: using the files in $DATA"
  $PY manifest "$DATA" || exit 4
fi

step "building (release)"
cargo build --release -p mtg-tools -p mtg-sim 2>&1 | grep -E "^(error|warning: unused)" -A5
[[ ${PIPESTATUS[0]} == 0 ]] || fail "cargo build"
TOOLS="$ROOT/target/release/mtg-tools"
SIM="$ROOT/target/release/mtg-sim"

step "new card names"
$PY new-names "$OUT/prev/oracle_cards.jsonl.gz" "$DATA/oracle_cards.jsonl.gz" "$OUT/new-names.txt" || fail "new-names"

step "CR changes"
$PY cr-diff "$OUT/prev/comprehensive-rules.txt" "$DATA/comprehensive-rules.txt" "$OUT/cr-diff.json" || fail "cr-diff"
"$TOOLS" cr-coverage --write "$OUT/cr-coverage.md" > "$OUT/cr-coverage.log" 2>&1 || fail "cr-coverage (see $OUT/cr-coverage.log)"

if [[ ! -d "$LOGS" ]] || [[ -z "$(ls -A "$LOGS" 2>/dev/null)" ]]; then
  step "structure log (the test suite with MTG_STRUCTURE_LOG; tests read the repository's data)"
  mkdir -p "$LOGS"
  LOGS=$(cd "$LOGS" && pwd)
  ( unset MTG_DATA_DIR; MTG_STRUCTURE_LOG="$LOGS" cargo test --workspace --no-fail-fast > "$OUT/structlog-tests.log" 2>&1 ) \
    || echo "warning: some tests failed with the structure log on (see $OUT/structlog-tests.log)"
fi

step "card tiers with the new data (sweep results carried over from $BASE)"
"$TOOLS" verified --logs "$LOGS" --fuzz-from "$OUT/prev/verified-cards.tsv" \
  --out "$OUT/tiers-unswept.tsv" > "$OUT/verified-unswept.log" 2>&1 || fail "verified (see $OUT/verified-unswept.log)"
# The cards the previous sweep says nothing about: new in the counted pool (new names, and
# cards that became legal), or with a changed text.
$PY sweep-names "$OUT/prev/oracle_cards.jsonl.gz" "$DATA/oracle_cards.jsonl.gz" \
  "$OUT/prev/verified-cards.tsv" "$OUT/tiers-unswept.tsv" "$OUT/new-cards.txt" "$OUT/sweep-cards.txt" \
  || fail "sweep-names"

FINAL="$OUT/tiers-unswept.tsv"
if [[ $SWEEP == 1 && -s "$OUT/sweep-cards.txt" ]]; then
  step "every-card sweep of the new and changed cards ($THREADS threads)"
  "$SIM" --every-card --threads "$THREADS" --names "$OUT/sweep-cards.txt" \
    --report "$OUT/every-card-new.tsv" > "$OUT/every-card-new.log" 2>&1
  code=$?
  # 1: some games failed, which the tiers record; anything else (stopped early on hung
  # games, a crash): the report doesn't cover every new card.
  case $code in
    0) ;;
    1) echo "note: some games of the new cards failed (see $OUT/every-card-new.log)" ;;
    *) fail "the sweep (exit $code: see $OUT/every-card-new.log)" ;;
  esac
  "$TOOLS" verified --logs "$LOGS" --fuzz-from "$OUT/prev/verified-cards.tsv" \
    --report "$OUT/every-card-new.tsv" --out "$OUT/verified-cards.tsv" \
    > "$OUT/verified.log" 2>&1 || fail "verified (see $OUT/verified.log)"
  FINAL="$OUT/verified-cards.tsv"
fi

step "report"
$PY report "$OUT/prev/verified-cards.tsv" "$FINAL" "$OUT/new-names.txt" "$OUT/new-cards.txt" "$OUT/cr-diff.json" \
  "$OUT/cr-coverage.md" "$ROOT" "$OUT/REPORT.md" || fail "report"
echo
echo "Next: review $OUT/REPORT.md. To adopt the new tiers: cp $FINAL docs/verified-cards.tsv"
echo "and regenerate docs/CARD_COVERAGE.md (mtg-tools card-coverage --write docs/CARD_COVERAGE.md);"
echo "commit data/ with its manifests."

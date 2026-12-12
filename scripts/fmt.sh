#!/usr/bin/env bash
# Formats every Rust file of the repository with rustfmt, or with --check only checks them
# (exit 1 and the diffs if one isn't formatted). CI's `fmt` job runs `scripts/fmt.sh --check`
# (docs/CI.md), and so does scripts/land.sh.
#
# `cargo fmt` alone doesn't reach every file: it formats the module tree from each crate's
# roots, and crates/mtg-engine/build.rs declares the modules of the directories agents add
# files to (src/kw, src/kwa, src/cards, src/oracle/patterns and tests/{cr,keywords,rulings,
# cards,actions,properties}) in generated files that are `include!`d, which rustfmt doesn't
# follow. So this script gives rustfmt every *.rs file git knows of (tracked, or new and not
# ignored) that exists, whichever module tree it belongs to: those directories, the others,
# and the fuzz workspace. rustfmt also formats the out-of-line modules a file declares, so
# some files are seen twice: harmless.
#
# The edition is the workspace's (Cargo.toml `edition = "2021"`; fuzz/Cargo.toml too): when
# it changes, change it here. Usage: scripts/fmt.sh [--check]
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
mode=()
case "${1:-}" in
  "") ;;
  --check) mode=(--check) ;;
  *) echo "usage: scripts/fmt.sh [--check]" >&2; exit 2 ;;
esac

command -v rustfmt >/dev/null || { echo "ERROR: rustfmt not found (rustup component add rustfmt)" >&2; exit 2; }

files=()
while IFS= read -r -d '' f; do
  [[ -f "$f" ]] && files+=("$f")
done < <(git ls-files -z --cached --others --exclude-standard -- '*.rs')
[[ ${#files[@]} -gt 0 ]] || { echo "ERROR: no Rust files found" >&2; exit 2; }

# xargs splits the list into command lines of the system's maximum length; it exits 123 if
# any rustfmt run failed (an unformatted file under --check, or a file rustfmt can't format).
if printf '%s\0' "${files[@]}" | xargs -0 rustfmt --edition 2021 "${mode[@]}"; then
  exit 0
fi
if [[ ${#mode[@]} -gt 0 ]]; then
  echo "ERROR: Rust files not formatted (diffs above: run scripts/fmt.sh and commit), or rustfmt" \
    "errors (above: fix those by hand, e.g. trailing whitespace in code rustfmt leaves as it is)." >&2
else
  echo "ERROR: rustfmt failed (above)." >&2
fi
exit 1

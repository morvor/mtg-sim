#!/usr/bin/env bash
# Mutation testing of the core engine files with cargo-mutants (see docs/MUTATION.md).
#
#   scripts/mutants.sh sba layers ...            # sample run, one file at a time
#   RERUN=1 scripts/mutants.sh sba               # re-run only the last run's missed/timeout
#                                                # mutants, into <stem>-rerun
#   RERUN=1 ONLY='mana.rs:1019' scripts/mutants.sh mana   # only the survivors matching
#                                                # (their names in today's list, after matching)
#   SAMPLE=1 scripts/mutants.sh trigger_timing   # every mutant instead of a 1-in-N sample
#   SAMPLE_SHARD=1 scripts/mutants.sh mana       # a different 1-in-10 sample (shard 1/10, not 0/10)
#   SAMPLE_SHARD=1 scripts/mutants.sh multiplayer/range   # a file under a subdirectory: its stem
#   FULL=1 scripts/mutants.sh simultaneous       # the same: a full run (every mutant, no shard)
#   FULL=1 RESUME=1 scripts/mutants.sh simultaneous   # continue an interrupted run of the same
#                                                # commit (same SAMPLE/FULL), skipping what it tested
#   SAMPLE_SHARD=1 RESUME=1 REV=abc1234 scripts/mutants.sh resolve   # continue an interrupted
#                                                # sample: its untested mutants, by name
#   FULL=1 REV=abc1234 scripts/mutants.sh x   # measure commit abc1234, not HEAD (RESUME too)
#   FULL=1 SHARD=0/2 scripts/mutants.sh triggers     # a full run of one contiguous slice of the
#                                                # file's mutants in `cargo mutants --list` order
#                                                # (half 1 of 2 here); the slice's names are saved
#                                                # in target/mutants/<stem>.shard
#   FULL=1 SHARD=0/2 RESUME=1 scripts/mutants.sh triggers   # continue it: the slice's untested
#                                                # mutants are applied and tested one by one
#   TIMEOUT=900 scripts/mutants.sh layers        # a longer test timeout per mutant (default 600 s;
#                                                # the unmutated mtg-engine suite takes ~290 s)
#
# Each file stem names crates/mtg-engine/src/<stem>.rs. Mutants run in a persistent copy of
# the committed tree (target/mutsrc, `--in-place` there) so every file reuses one incremental build;
# results land in target/mutants/<stem>/mutants.out and a summary line is printed.
# Sampling: cargo-mutants' round-robin shard 0/SAMPLE (default 10: mutants 0, 10, 20, ...
# in source order), except files with fewer than 60 mutants, which run in full.
# Machine limits (CLAUDE.md): one mutant at a time (implied by --in-place), CARGO_BUILD_JOBS=2,
# a global flock around every run.
set -euo pipefail
export CARGO_BUILD_JOBS=2
WT=$(git rev-parse --show-toplevel)
MS=$WT/target/mutsrc
OUT=$WT/target/mutants
SAMPLE=${SAMPLE:-10}
# FULL=1: every mutant of each file (no shard), as for the mutation-2 full runs.
[[ -n "${FULL:-}" ]] && SAMPLE=1
TIMEOUT=${TIMEOUT:-600}
# REV=<commit>: measure that commit instead of HEAD (keep a long run, and its RESUME, on the
# commit it started at while tests for its survivors are committed on top).
REV=${REV:-HEAD}
LOCK=${LOCK:-/tmp/cargo-heavy.lock}
mkdir -p "$MS" "$OUT"

# Applies and tests each mutant in ${names[@]} (diffs from $OUT/$stem.list.json) the way
# cargo-mutants does it: build (unviable if that fails), then the mtg-engine tests (missed if
# they pass, timeout after TIMEOUT seconds, caught otherwise); outcomes go to $mo/<outcome>.txt.
test_names() {
  for name in "${names[@]}"; do
    python3 - "$OUT/$stem.list.json" "$name" >"$OUT/cur.diff" <<'PY'
import json, sys
print(next(m["diff"] for m in json.load(open(sys.argv[1])) if m["name"] == sys.argv[2]), end="")
PY
    cp "$MS/$file" "$OUT/cur.orig"
    if ! patch -s "$MS/$file" <"$OUT/cur.diff"; then
      cp "$OUT/cur.orig" "$MS/$file"
      echo "$name" >>"$mo/unviable.txt"
      echo "UNVIABLE (patch failed) $name"
      continue
    fi
    outcome=$(flock "$LOCK" env CARGO_PROFILE_DEV_DEBUG=false bash -c '
      cd "$1" || exit
      timeout -k 10 900 cargo test -p mtg-engine --no-run >/dev/null 2>&1 || { echo unviable; exit; }
      timeout -k 10 "$2" cargo test -p mtg-engine >/dev/null 2>&1
      case $? in 0) echo missed ;; 124 | 137) echo timeout ;; *) echo caught ;; esac' _ "$MS" "$TIMEOUT")
    cp "$OUT/cur.orig" "$MS/$file"
    # The diff under cargo-mutants' own name for it, for a later RERUN's matching.
    mkdir -p "$mo/diff"
    [[ "$name" =~ ^(.*):([0-9]+):([0-9]+): ]] &&
      cp "$OUT/cur.diff" "$mo/diff/${BASH_REMATCH[1]//\//__}_line_${BASH_REMATCH[2]}_col_${BASH_REMATCH[3]}.diff"
    for o in caught missed timeout unviable; do
      grep -vxF -- "$name" "$mo/$o.txt" >"$mo/$o.tmp" || true
      mv "$mo/$o.tmp" "$mo/$o.txt"
    done
    echo "$name" >>"$mo/$outcome.txt"
    echo "${outcome^^} $name"
  done
}

for stem in "$@"; do
  # Fresh, unmutated source of the committed tree (an interrupted --in-place run may have
  # left a mutation behind; uncommitted work in progress must not break the baseline).
  # -m: fresh mtimes, so cargo rebuilds rather than reusing the last mutant's binaries.
  find "$MS" -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} +
  git -C "$WT" archive "$REV" | tar -C "$MS" -xmf -
  file=crates/mtg-engine/src/$stem.rs
  # A file under a subdirectory (multiplayer/range): its outputs go under target/mutants/multiplayer/.
  mkdir -p "$(dirname "$OUT/$stem")"
  n=$(cd "$MS" && cargo mutants --list -f "$file" | wc -l)
  k=$SAMPLE
  ((n < 60)) && k=1
  dest=$OUT/$stem
  args=(mutants --in-place -d "$MS" -f "$file" --timeout "$TIMEOUT" --build-timeout 900
    --cap-lints true --test-package mtg-engine)
  if [[ -n "${RERUN:-}" ]]; then
    prev=$OUT/$stem/mutants.out
    dest=$OUT/$stem-rerun
    k=1
    # Each survivor is found again in today's list of the file's mutants: the same mutation
    # in the same function whose diff (the mutated line and the lines around it, from the
    # earlier run's mutants.out/diff/, whitespace aside) matches best, then the same column
    # and the nearest line (edits elsewhere in the file may have moved it; line distance
    # alone can pick a neighbouring identical mutation). A best match whose diff is at most
    # half the same is reported as a weak match: usually the survivor's code is gone (at
    # exactly 0.50 too: the triggers.rs half-2 re-run matched a survivor whose code a fix
    # removed to an unrelated mutant of the same kind at 0.50).
    cat "$prev/missed.txt" "$prev/timeout.txt" 2>/dev/null >"$OUT/$stem.survivors"
    (cd "$MS" && cargo mutants --list --json --diff -f "$file") >"$OUT/$stem.list.json"
    names=()
    while IFS= read -r name; do
      # ONLY=<regex>: re-run just the survivors whose name in today's list matches (edits
      # above a survivor move its line: triggers.rs half 2's 2323:25 was 2374:25 there).
      [[ -z "${ONLY:-}" || "$name" =~ $ONLY ]] && names+=("$name")
    done < <(python3 - "$OUT/$stem.survivors" "$OUT/$stem.list.json" "$prev/diff" <<'PY'
import difflib, json, os, re, sys
pat = re.compile(r"^(.*?):(\d+):(\d+): (.*)$")
def body(diff):
    # The hunk without its file and @@ header lines (which carry line numbers), each line's
    # whitespace collapsed: a fix that wraps code in a block re-indents every line of it, and
    # with the indentation compared a re-indented survivor matched an unrelated mutant.
    return [" ".join(l.split()) for l in diff.splitlines() if not l.startswith(("---", "+++", "@@"))]
now = []
for m in json.load(open(sys.argv[2])):
    g = pat.match(m["name"])
    if g:
        now.append((*g.groups(), body(m["diff"])))
for line in open(sys.argv[1]).read().splitlines():
    m = pat.match(line)
    if not m:
        continue
    f, ln, col, rest = m.groups()
    cands = [c for c in now if c[0] == f and c[3] == rest]
    if not cands:
        print(f"no longer generated: {line}", file=sys.stderr)
        continue
    old = os.path.join(sys.argv[3], f"{f.replace('/', '__')}_line_{ln}_col_{col}.diff")
    ob = body(open(old).read()) if os.path.exists(old) else None
    def score(c):
        sim = difflib.SequenceMatcher(None, ob, c[4]).ratio() if ob is not None else 0
        return (-sim, c[2] != col, abs(int(c[1]) - int(ln)))
    best = min(cands, key=score)
    sim = -score(best)[0]
    if ob is not None and sim <= 0.5:
        # Most likely the survivor's code is gone and this is another mutant of the same kind.
        print(f"weak match (diff similarity {sim:.2f}): {line} -> {best[1]}:{best[2]}", file=sys.stderr)
    print(f"{best[0]}:{best[1]}:{best[2]}: {best[3]}")
PY
    )
    if ((${#names[@]} == 0)); then
      echo "== $stem: no survivors to re-run"
      continue
    fi
    # cargo-mutants 27.1 applies neither -F nor -E to "delete field" mutants (it would
    # test every one of them), so each survivor is applied and tested here (test_names).
    mo=$dest/mutants.out
    # A full re-run starts afresh; with ONLY, the other survivors' results are kept.
    [[ -z "${ONLY:-}" ]] && rm -rf "$dest"
    mkdir -p "$mo"
    touch "$mo"/{caught,missed,timeout,unviable}.txt
    echo "== $stem: re-running ${#names[@]} survivors"
    test_names
    c() { wc -l <"$mo/$1.txt"; }
    echo "== $stem: caught $(c caught) missed $(c missed) timeout $(c timeout) unviable $(c unviable)"
    continue
  fi
  # SAMPLE_SHARD=i: take round-robin shard i/SAMPLE instead of 0 (a fresh sample of a file
  # sampled before; mutation-2 used 1/10 for the files sampled 0/10 in October).
  ((k > 1)) && args+=(--shard "${SAMPLE_SHARD:-0}/$k" --sharding round-robin)
  if [[ -n "${SHARD:-}" ]]; then
    # SHARD=k/n: one contiguous slice of the mutants in list order. RESUME can't use
    # --iterate/-E here (cargo-mutants shards after those filters, which would shift the
    # slice), so it tests the slice's mutants that have no outcome yet itself.
    args+=(--shard "$SHARD" --sharding slice)
    [[ -z "${RESUME:-}" ]] &&
      (cd "$MS" && cargo mutants --list -f "$file" --shard "$SHARD" --sharding slice) >"$OUT/$stem.shard"
  elif [[ -n "${RESUME:-}" ]] && ((k > 1)); then
    # A sample's RESUME likewise tests the sample's untested mutants by name: --iterate/-E
    # would shift the round-robin shard as well (the resolve.rs fresh sample, Dec 4).
    (cd "$MS" && cargo mutants --list -f "$file" --shard "${SAMPLE_SHARD:-0}/$k" \
      --sharding round-robin) >"$OUT/$stem.shard"
  fi
  if [[ -n "${SHARD:-}" ]] || { [[ -n "${RESUME:-}" ]] && ((k > 1)); }; then
    if [[ -n "${RESUME:-}" ]]; then
      mo=$OUT/$stem/mutants.out
      mkdir -p "$mo"
      touch "$mo"/{caught,missed,timeout,unviable}.txt
      (cd "$MS" && cargo mutants --list --json --diff -f "$file") >"$OUT/$stem.list.json"
      names=()
      while IFS= read -r name; do
        grep -qxF -- "$name" "$mo"/{caught,missed,timeout,unviable}.txt || names+=("$name")
      done <"$OUT/$stem.shard"
      echo "== $stem: shard ${SHARD:-${SAMPLE_SHARD:-0}/$k (sample)}, resuming ${#names[@]} of $(wc -l <"$OUT/$stem.shard") mutants"
      ((${#names[@]} > 0)) && test_names
      c() { wc -l <"$mo/$1.txt"; }
      echo "== $stem: caught $(c caught) missed $(c missed) timeout $(c timeout) unviable $(c unviable)"
      continue
    fi
  fi
  if [[ -n "${RESUME:-}" ]]; then
    # RESUME=1: continue a run of the same commit that was interrupted (a machine restart).
    # The mutants it tested are skipped: caught and unviable ones through --iterate (which
    # reads the earlier results copied into <stem>-resume), missed and timed-out ones
    # through -E. The results are merged back into <stem>/mutants.out afterwards.
    prev=$OUT/$stem/mutants.out
    dest=$OUT/$stem-resume
    rm -rf "$dest"
    mkdir -p "$dest"
    cp -r "$prev" "$dest/mutants.out"
    args+=(--iterate)
    while IFS= read -r re; do args+=(-E "$re"); done < <(cat "$prev/missed.txt" "$prev/timeout.txt" 2>/dev/null |
      python3 -c 'import re, sys; [print("^" + re.escape(l.rstrip("\n")) + "$") for l in sys.stdin if l.strip()]')
  fi
  args+=(-o "$dest")
  echo "== $stem: $n mutants, sample 1/$k: cargo ${args[*]}"
  rc=0
  flock "$LOCK" env CARGO_PROFILE_DEV_DEBUG=false cargo "${args[@]}" || rc=$?
  # 0: all caught, 2: some missed, 3: some timed out; anything else (usage error, baseline
  # failure, interrupted) stops the driver.
  if ((rc != 0 && rc != 2 && rc != 3)); then
    echo "== $stem: cargo mutants failed with exit code $rc"
    exit "$rc"
  fi
  mo=$dest/mutants.out
  if [[ -n "${RESUME:-}" ]]; then
    # Merge: each mutant's latest outcome (this run's, else the interrupted run's).
    python3 - "$prev" "$mo" <<'PY'
import os, shutil, sys
prev, new = sys.argv[1:]
kinds = ["caught", "missed", "timeout", "unviable"]
def read(d, k):
    p = os.path.join(d, k + ".txt")
    return [l for l in open(p).read().splitlines() if l] if os.path.exists(p) else []
outcome = {}
for d in (prev, new):
    for k in kinds:
        for name in read(d, k):
            outcome[name] = k
for k in kinds:
    with open(os.path.join(prev, k + ".txt"), "w") as f:
        f.writelines(n + "\n" for n, o in outcome.items() if o == k)
src = os.path.join(new, "diff")
if os.path.isdir(src):
    os.makedirs(os.path.join(prev, "diff"), exist_ok=True)
    for name in os.listdir(src):
        shutil.copy(os.path.join(src, name), os.path.join(prev, "diff", name))
PY
    mo=$prev
  fi
  c() { [[ -f "$mo/$1.txt" ]] && wc -l <"$mo/$1.txt" || echo 0; }
  echo "== $stem: caught $(c caught) missed $(c missed) timeout $(c timeout) unviable $(c unviable)"
done

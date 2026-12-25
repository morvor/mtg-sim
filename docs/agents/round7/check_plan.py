#!/usr/bin/env python3
"""Check the round-7 card-support plan: every unsupported text is placed exactly once.

Runs `target/release/mtg-tools unsupported --paper --by-card` of this checkout (build it first) and
compares it with the item lists (items/cards7-*.texts.tsv) and round7/deferred.tsv. Fails on a live
text placed nowhere or twice, and on a listed text that round7/baseline.tsv (the live list when the
plan was made) doesn't have. Listed texts that compile since are counted, not a problem.
"""
import collections
import glob
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
AGENTS = os.path.dirname(HERE)
ROOT = os.path.dirname(os.path.dirname(AGENTS))


def pairs(lines):
    return {tuple(l.split("\t")[:2]) for l in lines if "\t" in l}


def main():
    out = subprocess.run(
        [os.path.join(ROOT, "target", "release", "mtg-tools"), "unsupported", "--paper",
         "--by-card", "--limit", "100000"],
        check=True, capture_output=True, text=True, cwd=ROOT).stdout
    live = pairs(out.splitlines())
    with open(os.path.join(HERE, "baseline.tsv"), encoding="utf-8") as f:
        baseline = pairs(f.read().splitlines())
    placed = collections.defaultdict(list)
    files = sorted(glob.glob(os.path.join(AGENTS, "items", "cards7-*.texts.tsv")))
    problems = []
    for path in files + [os.path.join(HERE, "deferred.tsv")]:
        name = os.path.basename(path)
        rows = []
        with open(path, encoding="utf-8") as f:
            for line in f.read().splitlines()[1:]:
                c = line.split("\t")
                if name == "deferred.tsv" and c[3].startswith("digital version"):
                    continue
                rows.append((c[2], c[1]))
        for r in rows:
            placed[r].append(name)
            if r not in baseline:
                problems.append(f"{name}: not in the baseline: {r}")
        print(f"{name}: {len(rows)} texts, {sum(r in live for r in rows)} still unsupported")
    for r in sorted(live | set(placed)):
        n = len(placed.get(r, []))
        if n != 1 and (r in live or n > 1):
            problems.append(f"placed {n} times: {r}")
    print("\n".join(problems) or f"OK: {len(live)} unsupported texts, each placed once")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())

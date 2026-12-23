#!/usr/bin/env python3
"""Builds the Arena card-id map (`grpId` -> card name, set) `mtg-tools arena-replay --grp-map` reads.

  python3 scripts/arena_grp_map.py [--input default-cards.jsonl.gz] [--out data/cache/arena-grp-map.tsv]

Scryfall's `default_cards` bulk file has one object per printing, with the `arena_id` of each
printing that has one (`data/oracle_cards.jsonl.gz` has one printing per card, so it knows only
one id per card). Without --input the file is downloaded (two requests, one after the other:
the bulk-data list and the file) into data/cache/, which is git-ignored, as is the map: both
can be made again at any time. Standard library only.

The map is a TSV: `grpId<TAB>name<TAB>set code`, sorted by id, after `#` comment lines. An id
Scryfall gives to printings of two different cards is left out and listed.
"""

import argparse
import collections
import gzip
import json
import os
import shutil
import sys
import urllib.request

BULK_API = "https://api.scryfall.com/bulk-data"
UA = {"User-Agent": "mtg-sim-arena-map/1.0", "Accept": "application/json;q=0.9,*/*;q=0.8"}
CACHE = os.path.join("data", "cache")


def get(url):
    return urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=300)


def download():
    """The `default_cards` file, in data/cache/ (kept under its dated name)."""
    with get(BULK_API) as r:
        entry = next(d for d in json.load(r)["data"] if d["type"] == "default_cards")
    # One object per line in either (`read` takes a JSON array's lines too).
    url = entry.get("jsonl_download_uri") or entry["download_uri"]
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, os.path.basename(url))
    if not os.path.exists(path):
        with get(url) as r, open(path + ".part", "wb") as f:
            shutil.copyfileobj(r, f)
        os.replace(path + ".part", path)
    return path


def read(path):
    """Every (arena id, name, set code) of the file, and the Arena printings without an id."""
    ids = collections.defaultdict(list)
    without = collections.Counter()
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", encoding="utf-8") as f:
        for line in f:
            line = line.strip().rstrip(",")
            if not line.startswith("{"):
                continue
            c = json.loads(line)
            if c.get("arena_id"):
                ids[c["arena_id"]].append((c["name"], c["set"]))
            elif "arena" in c.get("games", []):
                without[c["set"]] += 1
    return ids, without


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--input", help="a default_cards .jsonl(.gz) already downloaded")
    ap.add_argument("--out", default=os.path.join(CACHE, "arena-grp-map.tsv"))
    args = ap.parse_args()
    path = args.input or download()
    ids, without = read(path)
    if not ids:
        sys.exit(f"{path}: no printing with an arena_id")
    conflicts = {i: v for i, v in ids.items() if len({n for n, _ in v}) > 1}
    per_set = collections.Counter()
    os.makedirs(os.path.dirname(args.out) or ".", exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        f.write(f"# Arena grpId, card name, set code; from Scryfall's {os.path.basename(path)}\n")
        for i in sorted(ids):
            if i in conflicts:
                continue
            name, code = ids[i][0]
            per_set[code] += 1
            f.write(f"{i}\t{name}\t{code}\n")
    print(f"{args.out}: {sum(per_set.values())} ids of {len(per_set)} sets")
    for i, v in sorted(conflicts.items()):
        print(f"  left out, one id for two cards: {i} {v}")
    print("mapped ids per set: " + ", ".join(f"{s} {n}" for s, n in per_set.most_common()))
    print("Arena printings Scryfall has no id for, per set: " + ", ".join(f"{s} {n}" for s, n in without.most_common()))


if __name__ == "__main__":
    main()

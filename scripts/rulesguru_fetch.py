#!/usr/bin/env python3
"""Fetch RulesGuru questions (https://rulesguru.org) into a folder outside the repository.

  python3 -I scripts/rulesguru_fetch.py --out DIR rg-07        # a batch's open questions
  python3 -I scripts/rulesguru_fetch.py --out DIR 1234 1240    # questions by id
  python3 -I scripts/rulesguru_fetch.py --show DIR/1234.json   # the question, not the answer
  python3 -I scripts/rulesguru_fetch.py --answer DIR/1234.json # the answer, cited

The site's terms (docs/rulesguru/README.md): never commit a question's or an answer's text,
so DIR can't be inside the repository. One request every 6 seconds; it stops when the site
refuses one, and skips files DIR already has.
"""
import argparse
import json
import pathlib
import subprocess
import sys
import time
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent
API = "https://rulesguru.org/api/questions/?json="
AGENT = "Mozilla/5.0 (compatible; research)"
PAUSE = 6.0


def open_ids():
    rows = (ROOT / "docs/rulesguru/index.tsv").read_text().splitlines()[1:]
    return {int(r.split("\t")[0]) for r in rows if r.split("\t")[1] == "open"}


def ids_of(args):
    lines = (ROOT / "docs/rulesguru/batches.tsv").read_text().splitlines()
    batches = dict(line.split("\t", 1) for line in lines if line)
    ids = []
    for a in args:
        if a in batches:
            left = open_ids()
            ids += [int(i) for i in batches[a].split() if int(i) in left]
        elif a.isdigit():
            ids.append(int(a))
        else:
            sys.exit(f"{a!r} is neither a batch nor an id")
    return ids


def fetch(out, ids):
    out.mkdir(parents=True, exist_ok=True)
    failed, last = [], None
    for i in ids:
        path = out / f"{i}.json"
        if path.exists():
            continue
        if last is not None:
            time.sleep(max(0.0, last + PAUSE - time.monotonic()))
        url = API + urllib.parse.quote(json.dumps({"id": i}))
        r = subprocess.run(
            ["curl", "-sS", "-m", "60", "-A", AGENT, "-w", "\n%{http_code}", url],
            capture_output=True, text=True,
        )
        last = time.monotonic()
        body, _, code = r.stdout.rpartition("\n")
        if code in ("401", "403", "429"):
            sys.exit(f"the site refused question {i} (HTTP {code}): stopping")
        try:
            q = json.loads(body)
            q = q[0] if isinstance(q, list) else q
            if q["id"] != i:
                raise ValueError(f"got question {q['id']}")
            path.write_text(json.dumps(q))
            print(f"{i}: {path}")
        except (ValueError, KeyError, IndexError, TypeError) as e:
            failed.append(i)
            print(f"{i}: failed (HTTP {code}): {e}", file=sys.stderr)
    if failed:
        sys.exit("failed: " + " ".join(map(str, failed)))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--out", type=pathlib.Path)
    p.add_argument("--show", type=pathlib.Path)
    p.add_argument("--answer", type=pathlib.Path)
    p.add_argument("what", nargs="*")
    a = p.parse_args()
    if a.show:
        q = json.loads(a.show.read_text())
        print(f"{q['id']} (level {q['level']}, {q['complexity']}) {', '.join(q['tags'])}\n{q['url']}")
        for c in q["includedCards"]:
            print(f"  [{c['name']}] {c.get('manaCost') or ''} {c.get('type')}: {c.get('rulesText')}")
        print(q["questionSimple"])
    elif a.answer:
        print(json.loads(a.answer.read_text())["answerSimpleCited"])
    elif a.out and a.what:
        out = a.out.resolve()
        if out == ROOT or ROOT in out.parents:
            p.error("--out must be outside the repository (the site's terms)")
        fetch(out, ids_of(a.what))
    else:
        p.error("give --out DIR with a batch or ids, --show FILE or --answer FILE")


if __name__ == "__main__":
    main()

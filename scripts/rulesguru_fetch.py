#!/usr/bin/env python3
"""Fetch RulesGuru questions (https://rulesguru.org) into a folder outside the repository.

  python3 -I scripts/rulesguru_fetch.py --out DIR --rules 616,700,701 rg-11   # a batch's open questions
  python3 -I scripts/rulesguru_fetch.py --out DIR 1234 1240                   # questions by id
  python3 -I scripts/rulesguru_fetch.py --show DIR/1234.json   # the question, not the answer
  python3 -I scripts/rulesguru_fetch.py --answer DIR/1234.json # the answer, cited

The site's terms (docs/rulesguru/README.md): never commit a question's or an answer's text,
so DIR can't be inside the repository. A request asks for up to 20 questions, the next ones the
site has from the first id still wanted on, and only those asked for are kept. --rules (sections
or rules the batch's questions cite) has the site leave out the others, so that fewer requests
are needed. One request every five minutes (the site refused the sixth at one a minute, Dec 30,
2026); it stops when the site refuses one (after an HTTP 429 it refuses to run again with this
DIR that day: DIR/refused has the date), and skips files DIR already has.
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
PAUSE = 300.0
COUNT = 20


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


def index_ids():
    rows = (ROOT / "docs/rulesguru/index.tsv").read_text().splitlines()[1:]
    return sorted(int(r.split("\t")[0]) for r in rows)


def request(settings):
    url = API + urllib.parse.quote(json.dumps(settings))
    r = subprocess.run(
        ["curl", "-sS", "-m", "90", "-A", AGENT, "-w", "\n%{http_code}", url],
        capture_output=True, text=True,
    )
    body, _, code = r.stdout.rpartition("\n")
    return body, code


def fetch(out, ids, rules):
    out.mkdir(parents=True, exist_ok=True)
    refused = out / "refused"
    today = time.strftime("%Y-%m-%d", time.gmtime())
    if refused.exists() and refused.read_text().strip() == today:
        sys.exit(f"the site refused a request today ({today}, UTC): try another day")
    known = index_ids()
    left = sorted(i for i in set(ids) if not (out / f"{i}.json").exists())
    failed, last = [], None
    while left:
        first = left[0]
        # No more than the last one wanted: the site fails on a range with a broken question.
        window = [i for i in known if first <= i <= left[-1]]
        count = COUNT if rules else max(
            (n for n, i in enumerate(window[:COUNT], 1) if i in left), default=1)
        if last is not None:
            time.sleep(max(0.0, last + PAUSE - time.monotonic()))
        body, code = request({
            "count": min(count, COUNT), "previousId": first - 1, "legality": "all",
            "level": ["0", "1", "2", "3", "Corner Case"],
            "complexity": ["Simple", "Intermediate", "Complicated"],
            "tags": [], "rules": rules, "rulesConjunc": "OR",
        })
        last = time.monotonic()
        if code in ("401", "403", "429"):
            refused.write_text(today + "\n")
            sys.exit(f"the site refused the request from {first} on (HTTP {code}): stopping, "
                     f"{len(left)} left: {' '.join(map(str, left))}")
        try:
            got = {q["id"]: q for q in json.loads(body)}
        except (ValueError, KeyError, TypeError) as e:
            print(f"from {first} on: failed (HTTP {code}): {e}", file=sys.stderr)
            got = {}
        kept = [i for i in left if i in got]
        for i in kept:
            (out / f"{i}.json").write_text(json.dumps(got[i]))
        print(f"from {first} on: {len(got)} questions, kept {' '.join(map(str, kept))}", flush=True)
        if first not in got:
            failed.append(first)
        left = [i for i in left if i not in got and i != first]
    if failed:
        sys.exit("failed: " + " ".join(map(str, failed)))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--out", type=pathlib.Path)
    p.add_argument("--rules", default="", help="sections or rules, separated by commas")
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
        fetch(out, ids_of(a.what), [r for r in a.rules.split(",") if r])
    else:
        p.error("give --out DIR with a batch or ids, --show FILE or --answer FILE")


if __name__ == "__main__":
    main()

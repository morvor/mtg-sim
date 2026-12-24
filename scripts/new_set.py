#!/usr/bin/env python3
"""Helpers of scripts/new-set.sh (the new-card-set pipeline, docs/NEW_SET.md).

Standard library only. Subcommands:

  download-scryfall DATA_DIR TMP_DIR
                               Scryfall bulk data (oracle cards, rulings, oracle tags if
                               the bulk-data list has them) into DATA_DIR as .jsonl.gz,
                               updating DATA_DIR/manifest.json. Each file is downloaded
                               and converted in TMP_DIR first; DATA_DIR is written only
                               once all of them are in.
  download-cr DATA_DIR TMP_DIR [URL]
                               The Comprehensive Rules text into
                               DATA_DIR/comprehensive-rules.txt (URL, or the .txt link of
                               https://magic.wizards.com/en/rules), updating
                               DATA_DIR/rules-manifest.json.
  manifest DATA_DIR            Recompute sizes and sha256 in both manifests for files
                               replaced by hand (--offline); a manifest is rewritten only
                               when a file changed.
  new-names PREV.jsonl.gz NEW.jsonl.gz OUT
                               Card names in NEW but not in PREV (one per line).
  sweep-names PREV.jsonl.gz NEW.jsonl.gz PREV_TIERS.tsv NEW_TIERS.tsv NEW_OUT SWEEP_OUT
                               The counted cards PREV_TIERS doesn't list (new names, and
                               cards that became legal) into NEW_OUT; those and the cards
                               whose text changed, which the sweep needs, into SWEEP_OUT.
  cr-diff PREV.txt NEW.txt OUT.json
                               Rule numbers added, removed and changed.
  report BASE.tsv NEW.tsv NEW_NAMES NEW_CARDS CR_DIFF.json CR_COVERAGE.md REPO OUT.md
                               The markdown report: tiers before (BASE.tsv) and after
                               (NEW.tsv), new cards by tier, new rules without tests
                               (CR_COVERAGE.md from `mtg-tools cr-coverage --write`),
                               removed rules still cited in REPO's tests.
"""

import datetime
import gzip
import hashlib
import json
import os
import re
import shutil
import sys
import urllib.request

BULK_API = "https://api.scryfall.com/bulk-data"
RULES_PAGE = "https://magic.wizards.com/en/rules"
UA = {"User-Agent": "card-data-refresh/1.0", "Accept": "application/json;q=0.9,*/*;q=0.8"}
# Scryfall bulk-data type -> file in data/ (and key in manifest.json).
SCRYFALL_FILES = {
    "oracle_cards": "oracle_cards",
    "rulings": "rulings",
}


def now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3] + "Z"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def fetch(url, dest):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=600) as r, open(dest, "wb") as f:
        while True:
            chunk = r.read(1 << 20)
            if not chunk:
                break
            f.write(chunk)


def fetch_text(url):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=120) as r:
        return r.read().decode("utf-8", "replace")


def write_jsonl_gz(items, dest):
    """One JSON object per line, gzip without a timestamp (reproducible)."""
    tmp = dest + ".tmp"
    with open(tmp, "wb") as raw:
        with gzip.GzipFile(fileobj=raw, mode="wb", mtime=0, filename="") as gz:
            for it in items:
                gz.write(json.dumps(it, ensure_ascii=False, separators=(",", ":")).encode())
                gz.write(b"\n")
    os.replace(tmp, dest)


def load_bulk_file(path):
    """The entries of a downloaded bulk-data file: one JSON object per line, or one JSON
    array (the form Scryfall offered until late 2026); gzipped or not."""
    with open(path, "rb") as f:
        head = f.read(2)
    opener = gzip.open if head == b"\x1f\x8b" else open
    with opener(path, "rt", encoding="utf-8") as f:
        first = f.read(1)
        f.seek(0)
        if first == "[":
            return json.load(f)
        return [json.loads(line) for line in f if line.strip()]


def bulk_url(entry):
    """The download link of a bulk-data list entry: the JSON-lines file, or the JSON array
    when the entry has only that."""
    return entry.get("jsonl_download_uri") or entry.get("download_uri")


def read_manifest(path):
    try:
        with open(path) as f:
            return json.load(f)
    except FileNotFoundError:
        return {}


def write_manifest(path, m):
    with open(path, "w") as f:
        json.dump(m, f, indent=2)
        f.write("\n")


def oracle_tag_type(entries):
    """The bulk-data type holding Scryfall's oracle tags, if the list has one (not art or
    other tags: those aren't what data/oracle_tags.jsonl.gz holds)."""
    if "oracle_tags" in entries:
        return "oracle_tags"
    return next((t for t in entries if "oracle" in t and "tag" in t), None)


def download_scryfall(data_dir, tmpdir):
    listing = json.loads(fetch_text(BULK_API))
    entries = {e["type"]: e for e in listing.get("data", [])}
    wanted = dict(SCRYFALL_FILES)
    tag_type = oracle_tag_type(entries)
    if tag_type:
        wanted[tag_type] = "oracle_tags"
    else:
        print("note: the Scryfall bulk-data list has no oracle tags; data/oracle_tags.jsonl.gz "
              "is kept as it is (refresh it by hand, docs/NEW_SET.md)")
    os.makedirs(tmpdir, exist_ok=True)
    # Download and convert every file before touching data_dir: a failed download leaves
    # the data as it was, not half new.
    staged = []
    for kind, name in wanted.items():
        e = entries.get(kind)
        if not e:
            sys.exit(f"error: the Scryfall bulk-data list has no {kind!r} entry")
        url = bulk_url(e)
        if not url:
            sys.exit(f"error: the Scryfall bulk-data entry {kind!r} has no download link "
                     f"(its fields: {', '.join(sorted(e))})")
        raw = os.path.join(tmpdir, f"{kind}.download")
        size = e.get("compressed_size") or e.get("size", "?")
        print(f"downloading {kind} ({size} bytes, updated {e.get('updated_at')})")
        fetch(url, raw)
        items = load_bulk_file(raw)
        if not items or not all(isinstance(it, dict) for it in items):
            sys.exit(f"error: {kind}: expected a non-empty list of JSON objects")
        path = os.path.join(tmpdir, f"{name}.jsonl.gz")
        write_jsonl_gz(items, path)
        os.remove(raw)
        staged.append((name, e, path, len(items)))
    manifest_path = os.path.join(data_dir, "manifest.json")
    manifest = read_manifest(manifest_path)
    for name, e, path, count in staged:
        dest = os.path.join(data_dir, f"{name}.jsonl.gz")
        shutil.move(path, dest)
        manifest[name] = {
            "updated_at": e.get("updated_at"),
            "size": os.path.getsize(dest),
            "sha256": sha256(dest),
            "file": f"data/{name}.jsonl.gz",
            "fetched_at": now(),
            "source_url": bulk_url(e),
            "count": count,
        }
        print(f"  wrote {dest}: {count} entries")
    write_manifest(manifest_path, manifest)


def cr_url_from_rules_page():
    page = fetch_text(RULES_PAGE)
    links = sorted(set(re.findall(r'https://media\.wizards\.com/[^"\'<>]*?\.txt', page)))
    if not links:
        sys.exit(f"error: no .txt link on {RULES_PAGE}; pass --cr-url")
    # The newest by the date in the file name.
    return max(links, key=lambda u: re.findall(r"\d{8}", u) or [""]).replace(" ", "%20")


MONTHS = {m: i for i, m in enumerate(
    ["January", "February", "March", "April", "May", "June", "July", "August",
     "September", "October", "November", "December"], 1)}


def effective_date(text):
    m = re.search(r"effective as of (\w+) (\d+), (\d{4})", text)
    if not m or m.group(1) not in MONTHS:
        return None
    return f"{m.group(3)}-{MONTHS[m.group(1)]:02d}-{int(m.group(2)):02d}"


def download_cr(data_dir, tmpdir, url=None):
    url = url or cr_url_from_rules_page()
    print(f"downloading the Comprehensive Rules from {url}")
    dest = os.path.join(data_dir, "comprehensive-rules.txt")
    os.makedirs(tmpdir, exist_ok=True)
    tmp = os.path.join(tmpdir, "comprehensive-rules.txt.download")
    fetch(url, tmp)
    with open(tmp, "rb") as f:
        raw = f.read()
    os.remove(tmp)
    # Stored as UTF-8 without a byte-order mark, with LF line ends (the published file
    # has both a BOM and CRLF line ends).
    text = raw.decode("utf-8-sig").replace("\r\n", "\n")
    date = effective_date(text)
    if not date:
        sys.exit("error: the downloaded file doesn't say when it's effective: not the CR?")
    with open(dest, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    write_manifest(os.path.join(data_dir, "rules-manifest.json"), {
        "effective_date": date,
        "source_url": url,
        "file": "data/comprehensive-rules.txt",
        "size": os.path.getsize(dest),
        "sha256": sha256(dest),
        "fetched_at": now(),
        "normalized": "byte-order mark removed, CRLF line ends converted to LF",
    })
    print(f"  wrote {dest}: effective {date}")


def refresh_manifests(data_dir):
    """Sizes and hashes of files replaced by hand (a manifest whose files are unchanged
    is left as it is)."""
    mpath = os.path.join(data_dir, "manifest.json")
    m = read_manifest(mpath)
    changed = False
    for name in ["oracle_cards", "rulings", "oracle_tags"]:
        p = os.path.join(data_dir, f"{name}.jsonl.gz")
        if not os.path.exists(p):
            continue
        e = m.setdefault(name, {})
        size, digest = os.path.getsize(p), sha256(p)
        if e.get("sha256") != digest:
            print(f"manifest: {name} changed")
            changed = True
            e.update(size=size, sha256=digest, file=f"data/{name}.jsonl.gz",
                     fetched_at=e.get("fetched_at", "unknown (replaced by hand)"))
    if changed:
        write_manifest(mpath, m)
    rpath = os.path.join(data_dir, "rules-manifest.json")
    r = read_manifest(rpath)
    p = os.path.join(data_dir, "comprehensive-rules.txt")
    if os.path.exists(p):
        digest = sha256(p)
        if r.get("sha256") != digest:
            print("manifest: comprehensive-rules.txt changed")
            with open(p, encoding="utf-8-sig") as f:
                date = effective_date(f.read())
            r.update(size=os.path.getsize(p), sha256=digest,
                     file="data/comprehensive-rules.txt", effective_date=date)
            write_manifest(rpath, r)


def card_names(path):
    names = set()
    with gzip.open(path, "rt", encoding="utf-8") as f:
        for line in f:
            line = line.strip().rstrip(",")
            if not line or line in "[]":
                continue
            names.add(json.loads(line)["name"])
    return names


def new_names(prev, new, out):
    added = sorted(card_names(new) - card_names(prev))
    with open(out, "w") as f:
        f.writelines(n + "\n" for n in added)
    print(f"{len(added)} card names in the new data that the previous data doesn't have")


def oracle_texts(path):
    """Card name -> what the compiler reads: its faces' type lines, costs, texts, stats, color
    indicators and keywords."""
    out = {}
    with gzip.open(path, "rt", encoding="utf-8") as f:
        for line in f:
            c = json.loads(line)
            key = [
                [x.get(k) for k in ("mana_cost", "type_line", "oracle_text", "power", "toughness",
                                    "loyalty", "defense", "color_indicator", "keywords")]
                for x in [c, *(c.get("card_faces") or [])]
            ]
            out.setdefault(c["name"], []).append(key)
    return {n: sorted(map(json.dumps, v)) for n, v in out.items()}


def sweep_names(prev_cards, new_cards, prev_tiers, new_tiers, new_out, sweep_out):
    """The counted cards the previous sweep says nothing about: those the previous tier file
    doesn't list (new names, and cards that became legal), into `new_out`; these and the
    ones whose text changed into `sweep_out`."""
    before, after = read_tiers(prev_tiers), read_tiers(new_tiers)
    old, new = oracle_texts(prev_cards), oracle_texts(new_cards)
    listed = [n for n in after if n not in before]
    changed = [n for n in after if n in before and old.get(n) != new.get(n)]
    for path, names in ((new_out, listed), (sweep_out, sorted(listed + changed))):
        with open(path, "w") as f:
            f.writelines(n + "\n" for n in names)
    print(f"{len(listed)} new cards in the counted pool, {len(changed)} with a changed text")


RULE = re.compile(r"^(\d{3}(?:\.\d+[a-z]*)?)\.?\s+(.*)$")


def cr_rules(path):
    """Rule number -> text, from the numbered rules (after the contents, before the
    glossary)."""
    with open(path, encoding="utf-8-sig") as f:
        text = f.read().replace("\r\n", "\n")
    lines = text.split("\n")
    # The rules start at the second "100. General" (the first is in the contents) and end
    # at the glossary.
    starts = [i for i, l in enumerate(lines) if l.strip().startswith("100. General")]
    begin = starts[1] if len(starts) > 1 else 0
    end = next((i for i in range(begin, len(lines)) if lines[i].strip() == "Glossary"), len(lines))
    rules = {}
    for l in lines[begin:end]:
        m = RULE.match(l.strip())
        if m:
            rules[m.group(1)] = m.group(2).strip()
    return rules


def cr_diff(prev, new, out):
    a, b = cr_rules(prev), cr_rules(new)
    d = {
        "added": sorted(set(b) - set(a), key=sort_key),
        "removed": sorted(set(a) - set(b), key=sort_key),
        "changed": sorted((k for k in set(a) & set(b) if a[k] != b[k]), key=sort_key),
        "text": {k: b[k] for k in b},
    }
    with open(out, "w") as f:
        json.dump(d, f)
    print(f"CR: {len(d['added'])} rules added, {len(d['removed'])} removed, "
          f"{len(d['changed'])} changed")


def sort_key(rid):
    m = re.match(r"(\d+)(?:\.(\d+)([a-z]*))?", rid)
    return (int(m.group(1)), int(m.group(2) or 0), len(m.group(3) or ""), m.group(3) or "")


def read_tiers(path):
    tiers = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or line.startswith("name\t"):
                continue
            cols = line.rstrip("\n").split("\t")
            if len(cols) >= 2:
                tiers[cols[0]] = (cols[1], cols[2] if len(cols) > 2 else "")
    return tiers


TIERS = ["unsupported", "compiled", "round-trip", "verified"]


def uncovered_rules(cr_coverage_md):
    out = set()
    with open(cr_coverage_md, encoding="utf-8") as f:
        text = f.read()
    sec = text.split("## Uncovered rules", 1)
    if len(sec) == 2:
        body = sec[1].split("\n## ", 1)[0]
        out = set(re.findall(r"^- \*\*([0-9a-z.]+)\*\*", body, re.M))
    return out


def citations(repo, ids):
    """Rule id -> files citing it with cr!/cr_example!, for the given ids."""
    want, out = set(ids), {}
    pat = re.compile(r'cr(?:_example)?!\(([^)]*)\)', re.S)
    for root, dirs, files in os.walk(os.path.join(repo, "crates")):
        dirs[:] = [d for d in dirs if d != "target"]
        for fn in files:
            if not fn.endswith(".rs"):
                continue
            path = os.path.join(root, fn)
            with open(path, encoding="utf-8", errors="replace") as f:
                text = f.read()
            for m in pat.finditer(text):
                for rid in re.findall(r'"([0-9]{3}(?:\.[0-9]+[a-z]*)?)"', m.group(1)):
                    if rid in want:
                        out.setdefault(rid, set()).add(os.path.relpath(path, repo))
    return out


def report(base_tsv, new_tsv, names_file, listed_file, crdiff_json, cr_cov_md, repo, out):
    base, new = read_tiers(base_tsv), read_tiers(new_tsv)
    with open(names_file) as f:
        new_names = [l.strip() for l in f if l.strip()]
    with open(listed_file) as f:
        listed_new = [l.strip() for l in f if l.strip()]
    with open(crdiff_json) as f:
        crd = json.load(f)
    uncovered = uncovered_rules(cr_cov_md)
    cited_removed = citations(repo, crd["removed"])
    L = []
    L.append("# New card set report\n")
    L.append(f"Generated {now()}.\n")
    L.append("## Card tiers\n")
    L.append("| Tier | Before | After | Change |\n|---|---:|---:|---:|")
    for t in TIERS:
        b = sum(1 for v in base.values() if v[0] == t)
        a = sum(1 for v in new.values() if v[0] == t)
        L.append(f"| {t} | {b} | {a} | {a - b:+d} |")
    L.append(f"| total listed | {len(base)} | {len(new)} | {len(new) - len(base):+d} |\n")
    unlisted = sum(n not in new for n in new_names)
    L.append(f"## New cards ({len(listed_new)} listed, of which "
             f"{sum(n in new_names for n in listed_new)} have names new in the data and the others "
             f"became legal; {unlisted} more new names are not in the counted pool: tokens, "
             "digital-only, unplayable or unreleased cards)\n")
    for t in reversed(TIERS):
        group = [n for n in listed_new if new[n][0] == t]
        L.append(f"### {t} ({len(group)})\n")
        for n in group:
            why = new[n][1]
            L.append(f"- {n}" + (f": {why}" if why else ""))
        L.append("")
    moved = [(n, base[n][0], new[n][0]) for n in new if n in base and base[n][0] != new[n][0]
             and n not in new_names]
    up = [m for m in moved if TIERS.index(m[2]) > TIERS.index(m[1])]
    down = [m for m in moved if TIERS.index(m[2]) < TIERS.index(m[1])]
    L.append(f"## Existing cards whose tier changed ({len(down)} down, {len(up)} up)\n")
    L.append("Errata or new data can change a card's compiled text; a card that drops needs a look.\n")
    for n, b, a in down + up:
        L.append(f"- {n}: {b} -> {a}" + (f" ({new[n][1]})" if new[n][1] else ""))
    gone = [n for n in base if n not in new]
    L.append(f"\n## Cards no longer listed ({len(gone)})\n")
    L.extend(f"- {n}" for n in gone)
    L.append("\n## Comprehensive Rules\n")
    L.append(f"{len(crd['added'])} rules added, {len(crd['removed'])} removed, "
             f"{len(crd['changed'])} with changed text.\n")
    todo = [r for r in crd["added"] if r in uncovered]
    L.append(f"### New rules without a test, citation or exemption ({len(todo)})\n")
    for r in todo:
        L.append(f"- **{r}** {crd['text'].get(r, '')[:140]}")
    L.append(f"\n### Removed rules ({len(crd['removed'])})\n")
    L.append("A test citing one of these fails (`cr!` checks the rule exists): renumber or drop the citation.\n")
    for r in crd["removed"]:
        where = cited_removed.get(r, [])
        L.append(f"- **{r}**" + (f": cited in {', '.join(sorted(set(where)))}" if where else ""))
    L.append(f"\n### Rules with changed text ({len(crd['changed'])})\n")
    L.append("Tests citing them may need a look.\n")
    for r in crd["changed"]:
        L.append(f"- **{r}** {crd['text'].get(r, '')[:140]}")
    with open(out, "w", encoding="utf-8") as f:
        f.write("\n".join(L) + "\n")
    print(f"wrote {out}")


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    cmd, args = argv[1], argv[2:]
    if cmd == "download-scryfall":
        download_scryfall(*args)
    elif cmd == "download-cr":
        download_cr(*args)
    elif cmd == "manifest":
        refresh_manifests(*args)
    elif cmd == "new-names":
        new_names(*args)
    elif cmd == "sweep-names":
        sweep_names(*args)
    elif cmd == "cr-diff":
        cr_diff(*args)
    elif cmd == "report":
        report(*args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)

#!/usr/bin/env python3
"""Card notes of Wizards' release notes that Scryfall's rulings lack (docs/release-notes/README.md).

  python3 -I scripts/release_notes.py fetch DIR        # the pages, into DIR outside the repository
  python3 -I scripts/release_notes.py index DIR        # rewrite docs/release-notes/index.tsv
  python3 -I scripts/release_notes.py show DIR N01     # a batch's open notes, with their text
  python3 -I scripts/release_notes.py show DIR 1a2b3c4d "Card Name"   # notes by id or card
  python3 -I scripts/release_notes.py summary          # open, cited and exempt, by batch

The notes' text is Wizards': it's never committed, so DIR can't be inside the repository. The
index has a hash of each text, by which tests cite it (`release_note!`), and `index` keeps the
status and reason of the rows it already has.
"""
import collections
import gzip
import hashlib
import html
import json
import pathlib
import re
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
INDEX = ROOT / "docs/release-notes/index.tsv"
NOTES = ROOT / "docs/release-notes/notes.tsv"
UA = {"User-Agent": "Mozilla/5.0 (compatible; research)"}
BATCH = 80
QUOTES = str.maketrans({"’": "'", "‘": "'", "“": '"', "”": '"', "—": "-", "–": "-",
                        "−": "-", "™": None, "®": None, "\xa0": " "})


def norm(s):
    """A note's or ruling's text as compared and hashed: symbols as {T}, no markup, plain
    quotes and dashes, single spaces."""
    s = re.sub(r'<mana-icon mana="([^"]*)"[^>]*>', r"{\1}", s)
    s = html.unescape(re.sub(r"<[^>]+>", "", s)).translate(QUOTES).replace("…", "...")
    return re.sub(r"\s+", " ", s.replace(". . .", "...")).strip()


def loose(s):
    """Texts that differ only in this are the same note: case, punctuation, the symbols and
    the sites' names Scryfall and Wizards write differently."""
    s = s.lower().replace("gatherer.wizards.com", "wizards.com").replace("the battlefield", "")
    return re.sub(r"[^a-z0-9]+", "", s)


def note_id(text):
    return hashlib.sha256(text.encode()).hexdigest()[:8]


def pages():
    """key -> (date, url), from docs/release-notes/notes.tsv."""
    rows = [l.split("\t") for l in NOTES.read_text().splitlines()[1:] if l]
    return {k: (date, url) for k, date, url in rows}


def fetch(out):
    out.mkdir(parents=True, exist_ok=True)
    for key, (_, url) in pages().items():
        with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=120) as r:
            (out / f"{key}.html").write_bytes(r.read())
        print(f"{key}: {url}")


def card_notes(page):
    """[(names, text)] of a page: the notes under each group of card texts."""
    s = re.sub(r"\\u([0-9A-Fa-f]{4})", lambda m: chr(int(m[1], 16)), page)
    s = s.replace("\\n", "\n").replace('\\"', '"').replace("\\/", "/")
    item = re.compile(r'<p style="[^"]*courier[^"]*">(.*?)</p>|<li>(.*?)</li>|<h[1-6][^>]*>', re.S)
    out, names, last = [], [], None
    for m in item.finditer(s):
        if m[1] is not None:
            names = names if last == "card" else []
            names = names + [norm(re.split(r"<br\s*/?>", m[1])[0]).removesuffix(" (Playtest)")]
            last = "card"
        elif m[2] is not None:
            last = "note"
            if names:
                out.append((names, norm(m[2])))
        else:
            names, last = [], "heading"
    return out


def data(name):
    with gzip.open(ROOT / "data" / name, "rt", encoding="utf-8") as f:
        yield from map(json.loads, f)


def gist(text, card):
    """A note's words without the card's name (a ruling may say "a God" for "Mogis"),
    articles and plurals: one of the card's own rulings with the same gist is this note."""
    skip = set(re.findall(r"[a-z0-9]+", card.lower())) | set("a an the it s dr can make makes".split())
    return tuple(w.rstrip("s") for w in re.findall(r"[a-z0-9]+", text.lower()) if w not in skip)


def missing(folder):
    """id -> (key, the cards' names, text), for the notes no ruling in data/ has."""
    names, own = {}, collections.defaultdict(list)
    ids = {}
    for c in data("oracle_cards.jsonl.gz"):
        if c.get("set_type") not in ("token", "memorabilia", "minigame"):
            for n in {c["name"], c["name"].split(" // ")[0]}:
                names.setdefault(norm(n), c["name"])
            ids[c.get("oracle_id")] = c["name"]
    have = set()
    for r in data("rulings.jsonl.gz"):
        have.add(loose(norm(r["comment"])))
        own[ids.get(r["oracle_id"])].append(norm(r["comment"]))
    out = collections.OrderedDict()
    for key in pages():
        for cards, text in card_notes((folder / f"{key}.html").read_text(encoding="utf-8")):
            if loose(text) in have:
                continue
            # A note under several cards' texts is about the first with that name in the data.
            card = next((names[n] for n in cards if n in names), cards[0])
            if gist(text, card) in {gist(r, card) for r in own[card]}:
                continue
            row = out.setdefault(note_id(text), (key, [], text))
            if card not in row[1]:
                row[1].append(card)
    return out


def rows():
    if not INDEX.exists():
        return {}
    return {r[0]: r for r in (l.split("\t") for l in INDEX.read_text().splitlines()[1:]) if r[0]}


def index(folder):
    old, new, n = rows(), missing(folder), collections.Counter()
    lines = ["id\tnotes\tbatch\tstatus\treason\tcards"]
    for i, (rid, (key, cards, _)) in enumerate(new.items()):
        batch = old[rid][2] if rid in old else f"N{i // BATCH + 1:02}"
        status, reason = old[rid][3:5] if rid in old else ("open", "")
        lines.append("\t".join([rid, key, batch, status, reason, "; ".join(cards)]))
        n[key] += 1
    INDEX.write_text("\n".join(lines) + "\n")
    gone = [r for r in old if r not in new]
    print(f"{len(new)} notes ({dict(n)}); {len(gone)} no longer missing: {' '.join(gone)}")


def cited():
    """The ids the tests cite with `release_note!`."""
    call = re.compile(r'release_note!\(\s*"[^"]*",\s*"([0-9a-f]{8})"')
    files = ROOT.glob("crates/*/tests/**/*.rs")
    return {i for f in files for i in call.findall(f.read_text(encoding="utf-8"))}


def state(row, cites):
    return "cited" if row[0] in cites else row[3]


def summary():
    cites, by = cited(), collections.defaultdict(collections.Counter)
    for r in rows().values():
        by[r[2]][state(r, cites)] += 1
        by["all"][state(r, cites)] += 1
    for batch in sorted(by, key=lambda b: (b == "all", b)):
        print(batch, " ".join(f"{k} {by[batch][k]}" for k in ("open", "cited", "exempt")))


def show(folder, what):
    known, texts, cites = rows(), missing(folder), cited()
    for rid, (key, cards, text) in texts.items():
        row = known.get(rid, [rid, key, "-", "open", "", ""])
        batch = row[2] in what and state(row, cites) == "open"
        if batch or rid in what or set(cards) & set(what):
            print(f"[{rid}] {state(row, cites)} {key} {'; '.join(cards)}\n    {text}")


def main(argv):
    if argv[1:] == ["summary"]:
        return summary()
    if len(argv) < 3 or argv[1] not in ("fetch", "index", "show"):
        sys.exit(__doc__)
    folder = pathlib.Path(argv[2]).resolve()
    if folder == ROOT or ROOT in folder.parents:
        sys.exit("DIR must be outside the repository: the notes' text isn't committed")
    {"fetch": lambda: fetch(folder), "index": lambda: index(folder),
     "show": lambda: show(folder, argv[3:])}[argv[1]]()


if __name__ == "__main__":
    main(sys.argv)

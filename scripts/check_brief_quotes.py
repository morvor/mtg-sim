#!/usr/bin/env python3
"""Checks the quotations of a decisions brief, and the Rules fields of provisional register entries.

Two modes (run from the repository root):

  python3 scripts/check_brief_quotes.py quotes docs/agents/reports/decisions-brief-1.md
      Checks every quotation line of the brief: every line that starts with ">" (other than a
      lone ">", which separates two quotations of one blockquote) must be one of the forms
      below, and its quoted text must be found verbatim in the named source (whitespace runs,
      including markdown line wraps, count as one space). A quote may leave out parts of its
      source with "..." (each piece must then be found, in order, and be at least 15 characters
      long, so that an elision can't make a quote of a few common words pass). A quote may not
      name the checked file itself as its source. Exit status 1 on any problem.

        > CR 702.2c: "..."                  rule 702.2c of data/comprehensive-rules.txt (its own
                                             text and its "Example:" lines)
        > Card Name (2024-01-01): "..."     a Scryfall ruling of that card with that date
                                             (data/rulings.jsonl.gz; the card found by its name or
                                             a face's name, as `CardDb::by_name` finds it)
        > Oracle, Card Name: "..."          the card's Oracle text (data/oracle_cards.jsonl.gz;
                                             " / " stands for a line break)
        > Register <id>, <Field>: "..."     a field of a register entry (docs/interpretations/)
        > docs/path/file.md: "..."          any file of the repository (a report, an item, ...)

  python3 scripts/check_brief_quotes.py rules-fields [--all] [--entry ID ...] [--missing]
      For every provisional register entry (with --all, every entry), lists the cards it names
      anywhere in its text and every ruling of those cards, marked [quoted] when the entry's Rules
      field quotes it (a whole sentence of it, whitespace and quote marks normalized) and [NOT]
      otherwise; --missing lists only the [NOT] ones. Card names are found by the longest run of
      words that is a card's name or a face's name (a few common words that are also face names,
      such as "Status" or "Why", are ignored). A card the text names only in part ("Chatterfang" for
      Chatterfang, Squirrel General; "Kefnet" for God-Eternal Kefnet) is not found: check such names
      by hand. Which unquoted rulings bear on an entry's question is a judgment this mode leaves to
      its reader.
"""

import argparse
import gzip
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

FIELDS = ["Kind", "Status", "Unresolvable", "Rules", "Question", "Decision", "Alternatives", "Why", "Affects", "Code", "Tests"]

# Face names (or one-word card names) that the register's prose uses as ordinary words or as parts
# of other names: never taken as a card the entry names.
STOP_NAMES = {
    "Status", "Why", "What", "When", "Who", "Where", "Give", "Take", "Release", "Victory", "Exile",
    "Doctor", "X", "Spells", "Wizards", "Aether Revolt", "Dragonstorm", "Detective", "Spirit",
    "Oracle", "Chaos", "Lethal", "Gerrard", "Titania", "Mind", "Pull", "Collision", "Warden",
    "Melee", "Mimic", "Annex", "Archangel", "Lashknife", "Diminish", "There", "They're", "Their",
    "Return", "Dead", "Fortify", "Equipped", "Enchanted", "Sacrifice", "Discarding", "Lands",
    "Snow", "Plains", "Forest", "Island", "Swamp", "Mountain", "Treasure", "Treasures", "Zombies",
    "Brawl", "Wicked", "Phyrexian", "Omen", "Two-Headed Giant", "Experience", "Probe", "Colossus",
    "Aberrant", "Conspiracy", "Baldur's Gate", "Time Warp", "All Will Be One", "Regenerate",
    "Ertai", "Elesh Norn", "Vorinclex", "Nightmare",
}


# ---------------------------------------------------------------------------------------------
# Data


def collapse(s):
    """Whitespace runs as one space, trimmed."""
    return re.sub(r"\s+", " ", s).strip()


def loose(s):
    """`mtg_data::normalize_text`: quote marks and dashes made plain, whitespace collapsed, lower case."""
    table = {"‘": "'", "’": "'", "‛": "'", "“": '"', "”": '"',
             "–": "-", "—": "-", "−": "-"}
    return collapse("".join(table.get(c, c) for c in s)).lower()


class Data:
    def __init__(self, root=ROOT):
        self.root = root
        self._cards = None
        self._rulings = None
        self._cr = None
        self._register = None

    # Cards ------------------------------------------------------------------------------------
    def cards(self):
        if self._cards is None:
            cards = []
            with gzip.open(os.path.join(self.root, "data/oracle_cards.jsonl.gz"), "rt", encoding="utf-8") as f:
                for line in f:
                    cards.append(json.loads(line))
            by_name = {}
            for i, c in enumerate(cards):
                by_name.setdefault(c["name"].lower(), []).append(i)
                for face in c.get("card_faces") or []:
                    key = face["name"].lower()
                    if key != c["name"].lower():
                        by_name.setdefault(key, []).append(i)

            def playable(c):
                return c.get("layout") not in ("art_series", "token", "double_faced_token", "emblem", "front_card")

            def legal(c):
                return any(v in ("legal", "restricted") for v in (c.get("legalities") or {}).values())

            # The order `CardDb::by_name` prefers (crates/mtg-data/src/scryfall.rs).
            for key, idxs in by_name.items():
                idxs.sort(key=lambda i: (not playable(cards[i]), cards[i]["name"].lower() != key,
                                         not legal(cards[i]), i))
            self._cards = (cards, by_name)
        return self._cards

    def card(self, name):
        cards, by_name = self.cards()
        idxs = by_name.get(name.lower())
        return cards[idxs[0]] if idxs else None

    def names(self):
        """Every card and face name (exact spelling) of a playable card, for finding names in prose."""
        cards, by_name = self.cards()
        out = {}
        for c in cards:
            if c.get("layout") in ("art_series", "token", "double_faced_token", "emblem", "front_card"):
                continue
            for n in [c["name"]] + [f["name"] for f in c.get("card_faces") or []]:
                out.setdefault(n, None)
        for n in list(out):
            out[n] = self.card(n)
        return out

    def oracle_text(self, card):
        if card.get("oracle_text"):
            return card["oracle_text"]
        return "\n".join(f.get("oracle_text", "") for f in card.get("card_faces") or [])

    # Rulings ----------------------------------------------------------------------------------
    def rulings(self, oracle_id):
        if self._rulings is None:
            r = {}
            with gzip.open(os.path.join(self.root, "data/rulings.jsonl.gz"), "rt", encoding="utf-8") as f:
                for line in f:
                    x = json.loads(line)
                    r.setdefault(x["oracle_id"], []).append((x["published_at"], x["comment"]))
            self._rulings = r
        return self._rulings.get(oracle_id, [])

    # Comprehensive Rules ----------------------------------------------------------------------
    def cr(self):
        """Rule number (e.g. "702.2c", "118.12") -> (its own text, its block with the examples)."""
        if self._cr is None:
            rules = {}
            cur = None
            pat = re.compile(r"^(\d{3}(?:\.\d+[a-z]?)?)\.? (.*)$")
            with open(os.path.join(self.root, "data/comprehensive-rules.txt"), encoding="utf-8-sig") as f:
                for line in f:
                    line = line.rstrip("\n").rstrip("\r")
                    m = pat.match(line)
                    if m:
                        cur = m.group(1)
                        rules[cur] = [m.group(2), m.group(2)]
                    elif cur and line.startswith("Example:"):
                        rules[cur][1] += "\n" + line
                    elif not line.strip():
                        continue
                    else:
                        cur = None
            self._cr = rules
        return self._cr

    # Register ---------------------------------------------------------------------------------
    def register(self):
        if self._register is None:
            entries = []
            d = os.path.join(self.root, "docs/interpretations")
            for fn in sorted(os.listdir(d)):
                if not fn.endswith(".md"):
                    continue
                cur = None
                last = None
                with open(os.path.join(d, fn), encoding="utf-8-sig") as f:
                    for i, line in enumerate(f):
                        line = line.rstrip("\n")
                        if line.startswith("## "):
                            ident, _, title = line[3:].partition(":")
                            cur = {"id": ident.strip(), "title": title.strip(), "area": fn[:-3],
                                   "file": os.path.join("docs/interpretations", fn), "line": i + 1,
                                   "fields": {}, "text": line + "\n"}
                            entries.append(cur)
                            last = None
                            continue
                        if cur is None:
                            continue
                        cur["text"] += line + "\n"
                        m = re.match(r"- ([A-Za-z]+): ?(.*)$", line)
                        if m and m.group(1) in FIELDS and m.group(1) not in cur["fields"]:
                            cur["fields"][m.group(1)] = m.group(2)
                            last = m.group(1)
                        elif line.startswith("  ") and last:
                            cur["fields"][last] += "\n" + line.strip()
                        elif line.strip() == "":
                            last = None
            self._register = entries
        return self._register

    def entry(self, ident):
        for e in self.register():
            if e["id"] == ident:
                return e
        return None


# ---------------------------------------------------------------------------------------------
# Quotes


def pieces(text):
    """The parts of a quote that leaves out text with "...": the whole text first, then its pieces."""
    parts = [p for p in re.split(r"\s*(?:\.\.\.|…)\s*", text) if p.strip()]
    return parts


MIN_PIECE = 15
ELLIPSIS = re.compile(r"\.\.\.|…")


def short_pieces(text):
    """The pieces of an elided quote shorter than MIN_PIECE characters (none for a quote without "...")."""
    t = collapse(text)
    if not ELLIPSIS.search(t):
        return []
    return [p for p in pieces(t) if len(p) < MIN_PIECE]


def found_in(text, source):
    """True if `text` is in `source`, whitespace collapsed; or, if it leaves text out with "...", each
    of its pieces, every one at least MIN_PIECE characters long, in order."""
    t = collapse(text)
    s = collapse(source)
    if t and t in s:
        return True
    if not ELLIPSIS.search(t):
        return False
    pos = 0
    ps = pieces(t)
    if not ps or any(len(p) < MIN_PIECE for p in ps):
        return False
    for p in ps:
        k = s.find(p, pos)
        if k < 0:
            return False
        pos = k + len(p)
    return True


def found_loosely(text, source):
    return found_in(loose(text), loose(source))


QUOTE = re.compile(r'^> (?P<src>.+?): "(?P<text>.*)"\s*$')
RULING_SRC = re.compile(r"^(?P<card>.+) \((?P<date>\d{4}-\d{2}-\d{2})\)$")
CR_SRC = re.compile(r"^CR (?P<rule>\d{3}(?:\.\d+[a-z]?)?)$")
ORACLE_SRC = re.compile(r"^Oracle, (?P<card>.+)$")
REG_SRC = re.compile(r"^Register (?P<id>[a-z0-9-]+), (?P<field>[A-Za-z]+)$")
FILE_SRC = re.compile(r"^(?P<path>(?:docs|crates|scripts|data)/[^\s:]+)$")


def check_quote(data, src, text):
    """Returns (kind, problem or None)."""
    m = CR_SRC.match(src)
    if m:
        rule = data.cr().get(m.group("rule"))
        if rule is None:
            return "cr", f"no rule {m.group('rule')} in data/comprehensive-rules.txt"
        if found_in(text, rule[1]):
            return "cr", None
        hint = " (it matches once quote marks and dashes are normalized)" if found_loosely(text, rule[1]) else ""
        return "cr", f"not in CR {m.group('rule')}{hint}"
    m = ORACLE_SRC.match(src)
    if m:
        card = data.card(m.group("card"))
        if card is None:
            return "oracle", f"unknown card {m.group('card')!r}"
        oracle = data.oracle_text(card)
        variants = [oracle, oracle.replace("\n", " / ")]
        if any(found_in(text, v) for v in variants):
            return "oracle", None
        hint = " (it matches once quote marks and dashes are normalized)" if any(found_loosely(text, v) for v in variants) else ""
        return "oracle", f"not in {card['name']}'s Oracle text{hint}"
    m = REG_SRC.match(src)
    if m:
        e = data.entry(m.group("id"))
        if e is None:
            return "register", f"no register entry {m.group('id')!r}"
        field = m.group("field")
        value = e["title"] if field == "Title" else e["fields"].get(field)
        if value is None:
            return "register", f"entry {m.group('id')} has no field {field}"
        if found_in(text, value):
            return "register", None
        return "register", f"not in {m.group('id')}'s {field}"
    m = FILE_SRC.match(src)
    if m:
        path = os.path.join(data.root, m.group("path"))
        if not os.path.isfile(path):
            return "file", f"no file {m.group('path')}"
        with open(path, encoding="utf-8") as f:
            content = f.read()
        if found_in(text, content):
            return "file", None
        hint = " (it matches once quote marks and dashes are normalized)" if found_loosely(text, content) else ""
        return "file", f"not in {m.group('path')}{hint}"
    m = RULING_SRC.match(src)
    if m:
        card = data.card(m.group("card"))
        if card is None:
            return "ruling", f"unknown card {m.group('card')!r}"
        rs = data.rulings(card["oracle_id"])
        same_date = [t for (d, t) in rs if d == m.group("date")]
        if any(found_in(text, t) for t in same_date):
            return "ruling", None
        other = [d for (d, t) in rs if found_in(text, t)]
        if other:
            return "ruling", f"{card['name']}'s ruling is dated {other[0]}, not {m.group('date')}"
        hint = " (it matches once quote marks and dashes are normalized)" if any(found_loosely(text, t) for (d, t) in rs) else ""
        return "ruling", f"no ruling of {card['name']} dated {m.group('date')} has this text{hint}"
    return "unknown", f"unrecognized source {src!r}"


def cmd_quotes(args):
    data = Data()
    problems = []
    counts = {}
    with open(args.brief, encoding="utf-8") as f:
        lines = f.read().split("\n")
    in_code = False
    for n, line in enumerate(lines, 1):
        if line.startswith("```"):
            in_code = not in_code
            continue
        if in_code or not line.startswith(">"):
            continue
        if line.strip() == ">":
            continue  # a blank line inside a blockquote, between two quotations
        m = QUOTE.match(line)
        if not m:
            problems.append(f"{args.brief}:{n}: a quotation line not in a known form: {line[:100]!r}")
            counts["unparsed"] = counts.get("unparsed", 0) + 1
            continue
        fm = FILE_SRC.match(m.group("src"))
        if fm and os.path.abspath(os.path.join(data.root, fm.group("path"))) == os.path.abspath(args.brief):
            counts["self"] = counts.get("self", 0) + 1
            problems.append(f"{args.brief}:{n}: a quotation of the checked file itself: {m.group('text')[:120]!r}")
            continue
        kind, problem = check_quote(data, m.group("src"), m.group("text"))
        counts[kind] = counts.get(kind, 0) + 1
        if problem:
            short = short_pieces(m.group("text"))
            if short:
                problem += f" (elided pieces shorter than {MIN_PIECE} characters: {short!r})"
            problems.append(f"{args.brief}:{n}: {problem}: {m.group('text')[:120]!r}")
    total = sum(counts.values())
    summary = ", ".join(f"{k} {v}" for k, v in sorted(counts.items()))
    print(f"{total} quotations checked ({summary}); {len(problems)} problems")
    for p in problems:
        print(p)
    return 1 if problems else 0


# ---------------------------------------------------------------------------------------------
# Rules fields

LEAD = "(\"“'‘*`[_"
TRAIL = ".,;:)\"”'’*!?`]_"


def named_cards(text, names):
    """The cards a text names: at each word, the longest run of up to 8 words that is a card's name."""
    toks = re.findall(r"\S+", text)
    found = {}
    i = 0
    while i < len(toks):
        hit = 0
        for k in range(8, 0, -1):
            if i + k > len(toks):
                continue
            p = " ".join(toks[i:i + k]).lstrip(LEAD)
            for _ in range(3):
                q = p.rstrip(TRAIL)
                if q.endswith("'s") or q.endswith("’s"):
                    q = q[:-2]
                elif q.endswith("s'") or q.endswith("s’"):
                    q = q[:-1]
                p = q
            if p in names and p not in STOP_NAMES:
                card = names[p]
                found[card["name"]] = card
                hit = k
                break
        i += hit if hit else 1
    return found


def quoted_in(ruling, field):
    """True if the field quotes the ruling: the whole text, or one of its sentences of 25 characters or more."""
    r = loose(ruling)
    f = loose(field)
    if r in f:
        return True
    sents = [s for s in re.split(r"(?<=[.!?])\s+", r) if len(s) >= 25]
    return any(s in f for s in sents)


def cmd_rules_fields(args):
    data = Data()
    names = data.names()
    entries = data.register()
    total_unquoted = 0
    for e in entries:
        if args.entry and e["id"] not in args.entry:
            continue
        if not args.all and not args.entry and e["fields"].get("Status", "").strip().lower() != "provisional":
            continue
        rules = e["fields"].get("Rules", "")
        cards = named_cards(e["text"], names)
        print(f"=== {e['id']} ({e['file']}:{e['line']}): {len(cards)} cards named")
        for name in sorted(cards):
            card = cards[name]
            rs = data.rulings(card["oracle_id"])
            marks = [(d, t, quoted_in(t, rules)) for (d, t) in rs]
            nq = sum(1 for m in marks if not m[2])
            total_unquoted += nq
            print(f"  - {name}: {len(rs)} rulings, {len(rs) - nq} quoted in Rules")
            for d, t, q in marks:
                if args.missing and q:
                    continue
                print(f"      [{'quoted' if q else 'NOT'}] ({d}) {t}")
    print(f"{total_unquoted} rulings of the named cards not quoted in the Rules fields listed")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    q = sub.add_parser("quotes", help="check every quotation line of a brief")
    q.add_argument("brief")
    r = sub.add_parser("rules-fields", help="compare the named cards' rulings with the Rules fields")
    r.add_argument("--all", action="store_true", help="every entry, not only the provisional ones")
    r.add_argument("--entry", action="append", default=[], help="only this entry (repeatable)")
    r.add_argument("--missing", action="store_true", help="list only the rulings not quoted")
    args = ap.parse_args()
    if args.cmd == "quotes":
        return cmd_quotes(args)
    return cmd_rules_fields(args)


if __name__ == "__main__":
    sys.exit(main())

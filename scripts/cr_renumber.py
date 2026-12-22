#!/usr/bin/env python3
"""Renumbers the repository's Comprehensive Rules citations for a new CR.

Two steps (run from the repository root):

  python3 -I scripts/cr_renumber.py map OLD_CR NEW_CR --out docs/cr-maps/<old>_<new>.tsv
      Builds the rule map old -> new: every numbered rule of OLD_CR (its own text and its
      "Example:" paragraphs) is matched to the rule of NEW_CR with the same text, the rule
      numbers it mentions ("rule 712.4", "see 713.2a") compared as mapped, then by close
      text match (difflib ratio >= 0.6, nearest number first) among the rules not matched
      yet. The TSV has one row per rule of either CR:

        old  new  kind  similarity  note

      kind is one of
        same            same number, same text
        refs            same number, only the rule numbers it mentions renumbered
        reworded        same number, text changed (similarity < 1)
        moved           new number, same text (rule references compared as mapped)
        moved-reworded  new number, text changed (close match)
        removed         no rule of NEW_CR matches (new is empty)
        added           no rule of OLD_CR matches (old is empty)
      A map is a reviewed file: check every moved-reworded and removed row by hand. Matches
      decided by hand go in an overrides file (--overrides, `old<TAB>new<TAB>reason` per
      line, `#` comments; several old rules may map to one new rule): they replace the
      automatic match of their old rule, and their reason is the row's note.

  python3 -I scripts/cr_renumber.py changes MAP OLD_CR NEW_CR --notes NOTES --out CHANGES
      The classification sheet: one row per rule number that NEW_CR adds, OLD_CR removes or
      whose text changed (the numbers mtg-tools / new-set.sh report), with the map's
      match and a class: `renumbered` (moved, same text) and `references` (only the rule
      numbers it mentions changed) are automatic; every other row takes its class and
      note from NOTES (`rule<TAB>class<TAB>note`, keyed by the new number, or the old one
      for a rule whose number is gone), `wording` (no behavior change) or `behavior`
      (with its fix or follow-up). Rows without a note are listed and fail the command.

  python3 -I scripts/cr_renumber.py apply MAP [--since REV] [--dry-run] [PATH ...]
      Rewrites the old rule numbers of every moved and moved-reworded row to the new ones in
        * `cr!(...)` and `cr_example!(...)` citations in crates/**/*.rs,
        * comments of crates/**/*.rs where the number follows "CR ", "rule ", "rules " or
          sits in a list after one ("CR 712.4, 712.5"),
        * the first column of docs/cr-exemptions/*.tsv,
        * rule numbers in docs/interpretations/*.md (the register), anywhere,
        * in the living docs (LIVING_DOCS below) where the number follows "CR "/"rule ",
      or only in the PATHs given. Not rewritten (do them by hand): CLAUDE.md's engine map
      (bare section numbers), docs/RULING_DISCREPANCIES.md (it quotes archived CRs too),
      reports and logs (docs/agents/, docs/MUTATION.md: history), generated files, and
      comments naming a rule by a bare number ("(734.1)") or a file name ("r733_..."):
      grep the moved numbers in comments afterwards and fix those by hand. Every rewrite is printed (file:line old -> new).

      The rewrite is not idempotent (713.2 -> 714.2 -> 715.2 ...): run it once over the
      whole tree, and after that with --since REV, REV being the commit the tree was last
      renumbered at (e.g. your branch before merging the PR branch): only lines that the
      diff REV..HEAD adds are rewritten, i.e. citations that landed since. Lines you wrote
      after renumbering already cite new numbers: commit them before merging and pass the
      pre-merge commit as REV, so they are not in the diff. Removed rules cited anywhere
      are listed at the end (they need a hand decision: re-point or drop).
"""

import argparse
import difflib
import os
import re
import subprocess
import sys

RULE = re.compile(r"^(\d{3}(?:\.\d+[a-z]*)?)\.?\s+(.*)$")
NUM = r"\d{3}(?:\.\d+[a-z]?)?"
# A rule number mentioned in rule text.
REF = re.compile(r"(?<![\d.])(" + NUM + r")(?![\d]|\.\d)")


def sort_key(r):
    m = re.match(r"(\d+)(?:\.(\d+)([a-z]*))?$", r)
    return (int(m.group(1)), int(m.group(2) or 0) if m.group(2) else -1, m.group(3) or "")


def parse(path):
    """Rule number -> full text (the rule's line and its Example lines, one per line)."""
    with open(path, encoding="utf-8-sig") as f:
        text = f.read().replace("\r\n", "\n")
    lines = text.split("\n")
    starts = [i for i, l in enumerate(lines) if l.strip().startswith("100. General")]
    begin = starts[1] if len(starts) > 1 else 0
    end = next((i for i in range(begin, len(lines)) if lines[i].strip() == "Glossary"), len(lines))
    rules, cur = {}, None
    for l in lines[begin:end]:
        s = l.replace(" ", " ").strip()
        if not s:
            continue
        m = RULE.match(s)
        if m:
            cur = m.group(1)
            rules[cur] = [m.group(2).strip()]
        elif cur and s.startswith("Example"):
            rules[cur].append(s)
        elif cur:
            # A continuation paragraph belongs to the rule's text or its last example
            # (as mtg-data's parser reads it); whitespace runs count as one space.
            rules[cur][-1] += " " + s
    return {k: "\n".join(re.sub(r"\s+", " ", p) for p in v) for k, v in rules.items()}


def mask(text):
    return REF.sub("§", text)


def build_map(old, new):
    old_order = sorted(old, key=sort_key)
    new_order = sorted(new, key=sort_key)
    pos_new = {r: i for i, r in enumerate(new_order)}
    pos_old = {r: i for i, r in enumerate(old_order)}
    m = {}  # old -> new
    # 1. Same number, same text.
    for r in old_order:
        if r in new and old[r] == new[r]:
            m[r] = r
    # 2. Same masked text (references abstracted), nearest position first, until no change
    #    (a match makes the references of its neighbours checkable).
    by_mask = {}
    for r in new_order:
        by_mask.setdefault(mask(new[r]), []).append(r)
    used = set(m.values())
    for r in old_order:
        if r in m:
            continue
        cands = [c for c in by_mask.get(mask(old[r]), []) if c not in used]
        if not cands:
            continue
        # The candidate nearest in relative position (old rules shift, they don't jump).
        c = min(cands, key=lambda c: (c != r, abs(pos_new[c] / len(new_order) - pos_old[r] / len(old_order))))
        m[r] = c
        used.add(c)
    # 3. Close text match among the rest: same number first, then nearest position.
    rest_old = [r for r in old_order if r not in m]
    rest_new = [r for r in new_order if r not in used]
    scored = []
    for r in rest_old:
        for c in rest_new:
            # Only rules at the same depth (a section, a rule, a subrule).
            if (r.count(".") != c.count(".")) or (r[-1].isalpha() != c[-1].isalpha()):
                continue
            ratio = difflib.SequenceMatcher(None, mask(old[r]), mask(new[c]), autojunk=False).ratio()
            if ratio >= 0.6:
                dist = abs(pos_new[c] / len(new_order) - pos_old[r] / len(old_order))
                scored.append((-ratio, c != r, dist, r, c))
    scored.sort()
    for _, _, _, r, c in scored:
        if r in m or c in used:
            continue
        m[r] = c
        used.add(c)
    return m


def remap_refs(text, m):
    return REF.sub(lambda x: m.get(x.group(1), x.group(1)), text)


def cmd_map(a):
    old, new = parse(a.old), parse(a.new)
    m = build_map(old, new)
    notes = {}
    for line in open(a.overrides, encoding="utf-8") if a.overrides else []:
        if line.startswith("#") or not line.strip():
            continue
        o, n, why = line.rstrip("\n").split("\t")
        if o not in old or n not in new:
            sys.exit(f"override {o} -> {n}: no such rule")
        m[o] = n
        notes[(o, n)] = "by hand: " + why
    rows = []
    for r in sorted(old, key=sort_key):
        if r not in m:
            rows.append((r, "", "removed", ""))
            continue
        c = m[r]
        same_text = remap_refs(old[r], m) == new[c]
        ratio = 1.0 if same_text else difflib.SequenceMatcher(
            None, remap_refs(old[r], m), new[c], autojunk=False).ratio()
        if c == r:
            kind = ("same" if old[r] == new[c] else "refs") if same_text else "reworded"
        else:
            kind = "moved" if same_text else "moved-reworded"
        rows.append((r, c, kind, f"{ratio:.3f}"))
    for c in sorted(set(new) - set(m.values()), key=sort_key):
        # A new rule matched by an override elsewhere and nothing else is "added".
        rows.append(("", c, "added", ""))
    rows.sort(key=lambda x: sort_key(x[1] or x[0]))
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    with open(a.out, "w", encoding="utf-8") as f:
        f.write(f"# old\tnew\tkind\tsimilarity\tnote\t(cr_renumber.py map {a.old} {a.new})\n")
        for o, n, k, s in rows:
            f.write(f"{o}\t{n}\t{k}\t{s}\t{notes.get((o, n), '')}\n")
    counts = {}
    for _, _, k, _ in rows:
        counts[k] = counts.get(k, 0) + 1
    print(f"wrote {a.out}: " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())))


def cmd_changes(a):
    old, new = parse(a.old), parse(a.new)
    rows = [l.rstrip("\n").split("\t") for l in open(a.map, encoding="utf-8") if not l.startswith("#")]
    by_old = {r[0]: r for r in rows if r[0]}
    by_new = {}
    for r in rows:
        if r[1]:
            by_new.setdefault(r[1], []).append(r)
    notes = {}
    for line in open(a.notes, encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        k, cls, note = line.rstrip("\n").split("\t")
        notes[k] = (cls, note)
    nums = sorted(set(old) | set(new), key=sort_key)
    out, missing = [], []
    for n in nums:
        if n in old and n in new and old[n] == new[n]:
            # Same text, but the map may still flag it: a rule whose reference now names a
            # rule with other content (kind reworded/refs on an identical text) gets a row.
            if by_old.get(n, (n, n, "same"))[2] == "same":
                continue
        diff = "added" if n not in old else "removed" if n not in new else "changed"
        # The map's view: what the old rule n became, and what the new rule n came from.
        became = by_old.get(n)
        came = by_new.get(n, [])
        desc = []
        if n in old:
            desc.append(f"old {n} -> {became[1] or '(none)'} ({became[2]})")
        if n in new:
            src = [r for r in came if r[0]]
            desc.append(f"new {n} <- " + (", ".join(f"{r[0]} ({r[2]})" for r in src) or "(none)"))
        kinds = {became[2]} if became else set()
        kinds |= {r[2] for r in came}
        if n in notes:
            cls, note = notes[n]
        elif kinds <= {"moved", "same", "refs"} and (n not in new or any(r[0] for r in came)):
            cls, note = ("references", "") if kinds <= {"same", "refs"} else ("renumbered", "")
        else:
            cls, note = "", ""
            missing.append(n)
        out.append((n, diff, "; ".join(desc), cls, note))
    with open(a.out, "w", encoding="utf-8") as f:
        f.write("# rule\tnumber\tmap\tclass\tnote\n")
        for r in out:
            f.write("\t".join(r) + "\n")
    counts = {}
    for r in out:
        counts[(r[1], r[3])] = counts.get((r[1], r[3]), 0) + 1
    print(f"wrote {a.out}: {len(out)} rule numbers; " + ", ".join(f"{k[0]}/{k[1] or '?'} {v}" for k, v in sorted(counts.items())))
    unused = set(notes) - {r[0] for r in out}
    if unused:
        print("notes for rules that aren't changed: " + " ".join(sorted(unused, key=sort_key)))
    if missing:
        sys.exit("no class for: " + " ".join(missing))


def load_map(path):
    m, removed = {}, set()
    for line in open(path, encoding="utf-8"):
        if line.startswith("#"):
            continue
        p = line.rstrip("\n").split("\t")
        o, n, k = p[0], p[1], p[2]
        if k in ("moved", "moved-reworded") and o != n:
            m[o] = n
        elif k == "removed":
            removed.add(o)
    return m, removed


def added_lines(since):
    """file -> set of line numbers (1-based) that `git diff since HEAD` adds."""
    out = subprocess.run(["git", "diff", "--unified=0", "--no-color", since, "HEAD"],
                         capture_output=True, text=True, check=True).stdout
    res, cur = {}, None
    for line in out.split("\n"):
        if line.startswith("+++ "):
            cur = line[6:] if line.startswith("+++ b/") else None
        elif line.startswith("@@") and cur:
            mm = re.search(r"\+(\d+)(?:,(\d+))?", line)
            start, cnt = int(mm.group(1)), int(mm.group(2) or 1)
            res.setdefault(cur, set()).update(range(start, start + cnt))
    return res


LIVING_DOCS = ["docs/AGENT_PROTOCOL.md", "docs/DECISIONS.md", "docs/EVERY_CARD.md",
               "docs/PROPERTIES.md", "docs/DEFERRED.md"]


def files(paths):
    if paths:
        for p in paths:
            if os.path.isdir(p):
                for d, _, fs in os.walk(p):
                    for f in fs:
                        yield os.path.join(d, f)
            else:
                yield p
        return
    for d, dirs, fs in os.walk("crates"):
        dirs[:] = [x for x in dirs if x != "target"]
        for f in fs:
            if f.endswith(".rs"):
                yield os.path.join(d, f)
    for sub in ("docs/cr-exemptions", "docs/interpretations"):
        for f in sorted(os.listdir(sub)):
            yield os.path.join(sub, f)
    yield from LIVING_DOCS


NUMTOK = re.compile(r"(?<![\w.])(" + NUM + r")(?![\w]|\.\d)")
CITE = re.compile(r"(cr(?:_example)?!\s*\()([^)]*)(\))")
COMMENT_LIST = re.compile(r"(?:\bCR|\b[Rr]ules?)\s+" + NUM + r"(?:(?:,\s*|\s*[–-]\s*|,?\s+(?:and|or)\s+|\s*/\s*)" + NUM + r")*")


def rewrite_line(path, line, m, cited, in_cite=False):
    def sub_nums(s):
        def f(x):
            cited.add(x.group(1))
            return m.get(x.group(1), x.group(1))
        return NUMTOK.sub(f, s)

    if path.endswith(".rs"):
        if in_cite:
            # The continuation of a `cr!(` spread over several lines: its string literals.
            line = re.sub(r'"(' + NUM + r')"', lambda y: '"' + sub_nums(y.group(1)) + '"', line)
        line2 = CITE.sub(lambda x: x.group(1) + re.sub(r'"(' + NUM + r')"',
                                                      lambda y: '"' + sub_nums(y.group(1)) + '"', x.group(2)) + x.group(3), line)
        # Comments: rule numbers after "CR"/"rule" (and lists of them).
        ci = line2.find("//")
        if ci >= 0:
            head, tail = line2[:ci], line2[ci:]
            tail = COMMENT_LIST.sub(lambda x: sub_nums(x.group(0)), tail)
            line2 = head + tail
        return line2
    if "cr-exemptions" in path and path.endswith(".tsv"):
        p = line.split("\t", 1)
        if re.fullmatch(NUM, p[0]):
            p[0] = sub_nums(p[0])
        return "\t".join(p)
    if "docs/interpretations" in path:
        # The register: every rule number.
        return sub_nums(line)
    # Other prose: rule numbers after "CR"/"rule" (and lists of them).
    return COMMENT_LIST.sub(lambda x: sub_nums(x.group(0)), line)


def cmd_apply(a):
    m, removed = load_map(a.map)
    only = added_lines(a.since) if a.since else None
    changed_files = 0
    cited_removed = {}
    for path in files(a.paths):
        norm = os.path.normpath(path)
        if only is not None and norm not in only:
            continue
        try:
            with open(path, encoding="utf-8") as f:
                lines = f.read().split("\n")
        except (UnicodeDecodeError, FileNotFoundError):
            continue
        out, dirty, in_cite = [], False, False
        for i, line in enumerate(lines, 1):
            was_in_cite = in_cite
            if path.endswith(".rs"):
                # A `cr!(` whose closing parenthesis is on a later line.
                if in_cite:
                    in_cite = ")" not in line
                else:
                    in_cite = bool(re.search(r"cr(?:_example)?!\s*\([^)]*$", line))
            if only is not None and i not in only[norm]:
                out.append(line)
                continue
            cited = set()
            new = rewrite_line(path, line, m, cited, was_in_cite)
            for r in cited & removed:
                cited_removed.setdefault(r, []).append(f"{norm}:{i}")
            if new != line:
                dirty = True
                print(f"{norm}:{i}: {line.strip()[:110]}\n    -> {new.strip()[:110]}")
            out.append(new)
        if dirty:
            changed_files += 1
            if not a.dry_run:
                with open(path, "w", encoding="utf-8") as f:
                    f.write("\n".join(out))
    print(f"{changed_files} files {'would be ' if a.dry_run else ''}rewritten")
    if cited_removed:
        print("\nREMOVED rules still cited (re-point or drop by hand):")
        for r in sorted(cited_removed, key=sort_key):
            print(f"  {r}: {', '.join(cited_removed[r])}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("map")
    p.add_argument("old")
    p.add_argument("new")
    p.add_argument("--out", required=True)
    p.add_argument("--overrides")
    p = sub.add_parser("changes")
    p.add_argument("map")
    p.add_argument("old")
    p.add_argument("new")
    p.add_argument("--notes", required=True)
    p.add_argument("--out", required=True)
    p = sub.add_parser("apply")
    p.add_argument("map")
    p.add_argument("--since")
    p.add_argument("--dry-run", action="store_true")
    p.add_argument("paths", nargs="*")
    a = ap.parse_args()
    {"map": cmd_map, "changes": cmd_changes, "apply": cmd_apply}[a.cmd](a)


if __name__ == "__main__":
    main()

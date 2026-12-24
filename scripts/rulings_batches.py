#!/usr/bin/env python3
"""Work plan for testing every Scryfall ruling.

Coverage is counted per ruling text: a text shared by several cards is covered by a test
on any card it applies to (choose a card with typical wording; when the cards word the
relevant ability differently, test each wording). Whether every individual card compiles
and behaves correctly is checked separately, on every card.

This script splits every ruling text into batches of similar ones, deterministically from
the data files alone, so a batch id (P001, ...) means the same thing on every machine.
Texts are grouped by the keyword they discuss (Scryfall `keywords`) or, otherwise, by the
cards' function (Scryfall Tagger oracle tags), so a batch covers one kind of ability.

Status comes from the repo: a text is CITED when a test has ruling!("<card or face name>",
"<substring of that ruling>") for any card with that ruling, EXEMPT when a line of
docs/rulings-exemptions/*.tsv (`Card<TAB>substring<TAB>reason`) names a card with that
ruling and a substring of it (the same text on another card is exempt too, as a citation
covers it; a different text that merely contains the substring isn't), DEFERRED when
every card it applies to is deferred (docs/DEFERRED.md: digital-only cards, sticker sheets
and the cards deferred with them, cards not legal in any format, the dexterity cards
Chaos Orb and Falling Star, the Conspiracy face-down draft cards), OPEN otherwise.

The texts in scope are those of playable cards (not tokens, emblems or art cards) that
aren't out of scope by owner decision (Contraptions, host/augment); a text found only on
excluded cards is counted as excluded. `mtg-tools rulings-coverage` counts the same way
(its `out_of_scope_reason`, `deferred_reason` and exemption matching mirror this script),
both print the same `rulings: texts=... cited=... exempt=... open=... deferred=...
excluded=...` line, and `cargo test -p mtg-tools` fails when the two lines differ.

Usage (from the repo root):
  python3 scripts/rulings_batches.py summary            # overall coverage
  python3 scripts/rulings_batches.py list               # every batch with status counts
  python3 scripts/rulings_batches.py show P042 [--open] # one batch as JSON
  python3 scripts/rulings_batches.py open [trk frc ...] # the OPEN texts, by card (of these sets)
  python3 scripts/rulings_batches.py card "Card Name"   # one card's rulings and status
"""
import collections
import glob
import gzip
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUDGET = 150  # ruling texts per batch
# Layouts that aren't playable cards; mirrors `ScryfallCard::is_playable_card` in
# crates/mtg-data/src/scryfall.rs.
EXCLUDED_LAYOUTS = {'art_series', 'token', 'double_faced_token', 'emblem', 'front_card'}
# Tagger tags about names, art, flavor or printing say nothing about what a card does.
NONFUNCTIONAL = re.compile(
    r'portmanteau|pun|alliteration|english word|fun ruling|black border|aesthetic|'
    r'flavor|art-|-art|reprint|misprint|storyline|in-cards|cycle|name|reference|joke|'
    r'homage|tribute|iconic|sketch', re.I)


def normalize(s):
    s = (s.replace('‘', "'").replace('’', "'").replace('‛', "'")
         .replace('“', '"').replace('”', '"')
         .replace('–', '-').replace('—', '-').replace('−', '-'))
    return ' '.join(s.split())


def faces(c):
    return c.get('card_faces') or [c]


def out_of_scope(c):
    """Contraptions and host/augment cards are out of scope for now (docs/DEFERRED.md);
    mirrors `ScryfallCard::out_of_scope_reason` in crates/mtg-data/src/scryfall.rs."""
    if c.get('layout') in ('host', 'augment'):
        return 'host/augment'
    txt = ' '.join((f.get('type_line') or '') + ' ' + (f.get('oracle_text') or '')
                   for f in faces(c))
    if 'Contraption' in txt or re.search(r'\bassemble\b', txt, re.I):
        return 'Contraptions'
    return None


# Formats played with paper cards; mirrors `PAPER_FORMATS` in crates/mtg-data/src/scryfall.rs.
PAPER_FORMATS = ('standard', 'pioneer', 'modern', 'legacy', 'vintage', 'pauper', 'commander',
                 'oathbreaker', 'paupercommander', 'duel', 'oldschool', 'premodern', 'predh')


# Digital versions of paper cards that the legality rule would count as paper; mirrors
# `DIGITAL_VERSIONS` in crates/mtg-data/src/scryfall.rs ("Name Sticker" Goblin is the MTGO
# version of _____ Goblin, listed legal in Commander).
DIGITAL_VERSIONS = ('"Name Sticker" Goblin',)


def is_paper(c):
    """A paper card: one with a paper printing (`ScryfallCard::is_paper` in mtg-data, the
    same rule). The oracle record's `games` describes one printing, which for about a
    thousand paper cards is an online-only reprint (Masters Edition, Tempest Remastered,
    Vintage Masters, ...), so a card is also paper if it is legal, restricted or banned in a
    paper format. Cards with no paper printing and the "A-" digital versions are not."""
    if c.get('name') in DIGITAL_VERSIONS:
        return False
    games = c.get('games') or []
    if not games or 'paper' in games:
        return True
    legal = c.get('legalities') or {}
    return any(legal.get(f) in ('legal', 'restricted', 'banned') for f in PAPER_FORMATS)


def deferred(c):
    """Cards the project has decided not to support for now (docs/DEFERRED.md):
    digital-only cards, sticker sheets and the cards deferred with them, cards not legal
    in any format, the dexterity cards and the Conspiracy face-down draft cards; mirrors
    `ScryfallCard::deferred_reason` in crates/mtg-data/src/scryfall.rs (the two name lists
    below mirror `FACE_DOWN_DRAFT_CARDS` and `STICKER_DEFERRED_CARDS` there)."""
    if not is_paper(c):
        return 'digital-only'
    if 'Stickers' in (c.get('type_line') or ''):
        return 'sticker sheet'
    if not any(v in ('legal', 'restricted') for v in (c.get('legalities') or {}).values()):
        return 'not legal in any format'
    # A physical flip onto the table. Of the cards that get here (legal or restricted
    # somewhere), this matches exactly Chaos Orb and Falling Star; the other cards with
    # these words (Cover the Spot, Landfill, Orcish Paratroopers, Trapeze Artist) aren't
    # legal in any format and are deferred above.
    if any('from a height of at least one foot' in (f.get('oracle_text') or '').lower()
           for f in faces(c)):
        return 'dexterity card'
    if c.get('name') in FACE_DOWN_DRAFT_CARDS:
        return 'Conspiracy face-down draft card'
    if c.get('name') in STICKER_DEFERRED_CARDS:
        return 'deferred with the sticker sheets'
    return None


# Conspiracy cards whose draft abilities need a simulated draft table in which each player
# sees different booster packs (docs/DEFERRED.md, "Conspiracy face-down draft cards").
FACE_DOWN_DRAFT_CARDS = {
    'Agent of Acquisitions', 'Archdemon of Paliano', 'Deal Broker',
    'Illusionary Informant', 'Whispergear Sneak',
}


# Cards whose sticker abilities need sticker sheets and are deferred with them
# (docs/DEFERRED.md, "Cards deferred with the sheets"; keep the two lists in step).
STICKER_DEFERRED_CARDS = {
    'Wizards of the _____', '_____ Goblin', 'Wolf in _____ Clothing',
    'Last Voyage of the _____', '_____ _____ Rocketship', 'Pin Collection',
    'Roxi, Publicist to the Stars', 'Done for the Day', 'Goblin Airbrusher',
    'Wee Champion', 'A Good Day to Pie', '_____ Balls of Fire', 'Make a _____ Splash',
    'Tusk and Whiskers', 'Unlawful Entry', 'Fight the _____ Fight',
    'Ambassador Blorpityblorpboop', 'Clandestine Chameleon', 'Scampire', 'Lineprancers',
    'Proficient Pyrodancer', 'Baaallerina', '_____ _____ _____ Trespasser',
    'Sword-Swallowing Seraph',
}


def load():
    cards = {}  # oracle_id -> card
    for line in gzip.open(os.path.join(ROOT, 'data/oracle_cards.jsonl.gz'), 'rt'):
        c = json.loads(line)
        oid = c.get('oracle_id')
        if oid and oid not in cards and c.get('layout') not in EXCLUDED_LAYOUTS:
            cards[oid] = c
    names = {}  # lowercase full or face name -> oracle_id (like CardDb::by_name)
    for oid in sorted(cards, key=lambda o: cards[o]['name']):
        c = cards[oid]
        for n in [c['name']] + [f.get('name', '') for f in faces(c)]:
            if n:
                names.setdefault(n.lower(), oid)
    texts = collections.defaultdict(set)  # oracle_id -> ruling texts
    all_texts = set()  # every ruling text in the data, whatever card it's on
    for line in gzip.open(os.path.join(ROOT, 'data/rulings.jsonl.gz'), 'rt'):
        r = json.loads(line)
        all_texts.add(r['comment'])
        if r.get('oracle_id') in cards:
            texts[r['oracle_id']].add(r['comment'])
    tags = collections.defaultdict(list)  # oracle_id -> [(tag, global size)]
    for line in gzip.open(os.path.join(ROOT, 'data/oracle_tags.jsonl.gz'), 'rt'):
        t = json.loads(line)
        if t.get('type') != 'oracle' or NONFUNCTIONAL.search(t['label']):
            continue
        ids = sorted({x['oracle_id'] for x in t.get('taggings', [])})
        for o in ids:
            if o in cards:
                tags[o].append((t['label'], len(ids)))
    return cards, names, texts, tags, all_texts


def function_tag(tagl):
    """A medium-specific functional tag: the broadest tag with 20-400 cards, else the
    tag closest to that range."""
    if not tagl:
        return None
    inside = [t for t in tagl if 20 <= t[1] <= 400]
    if inside:
        return max(inside, key=lambda t: (t[1], t[0]))[0]
    return min(tagl, key=lambda t: (min(abs(t[1] - 20), abs(t[1] - 400)), t[0]))[0]


def type_key(c):
    tl = (c.get('type_line') or faces(c)[0].get('type_line') or '').split(' // ')[0]
    for k in ['Creature', 'Planeswalker', 'Instant', 'Sorcery', 'Enchantment', 'Artifact',
              'Land', 'Battle']:
        if k in tl:
            return 'type: ' + k.lower()
    return 'type: other'


def plan():
    cards, names, texts, tags, all_texts = load()
    by_text = collections.defaultdict(list)
    oos = []
    for oid in sorted(texts, key=lambda o: cards[o]['name']):
        why = out_of_scope(cards[oid])
        for t in sorted(texts[oid]):
            if why:
                oos.append((cards[oid]['name'], t, why))
            else:
                by_text[t].append(oid)
    groups = []  # (key, text, [oid])
    for t in sorted(by_text):
        oids = by_text[t]
        low = t.lower()
        shared_kw = sorted(set.intersection(*[set(cards[o].get('keywords') or []) for o in oids]))
        kw = [k for k in shared_kw if k.lower() in low]
        if kw:
            key = 'keyword: ' + kw[0]
        else:
            ft = collections.Counter(function_tag(tags[o]) for o in oids)
            ft.pop(None, None)
            if ft:
                key = 'function: ' + min(ft.items(), key=lambda kv: (-kv[1], kv[0]))[0]
            else:
                key = type_key(cards[oids[0]])
        groups.append((key, t, oids))
    groups.sort(key=lambda g: (g[0], g[1]))
    batches = [groups[i:i + BUDGET] for i in range(0, len(groups), BUDGET)]
    ids = {f'P{i:03d}': b for i, b in enumerate(batches, 1)}
    return cards, names, ids, oos, texts, len(all_texts)


def name_index(cards):
    """Lowercase full or face name -> every oracle_id with that name (two cards can share
    a name, e.g. Liberate and an Un-set split card with a Liberate half)."""
    all_oids = collections.defaultdict(list)
    for oid, c in (cards or {}).items():
        for n in {c['name']} | {f.get('name', '') for f in faces(c)}:
            if n:
                all_oids[n.lower()].append(oid)
    return all_oids


def unescape(s):
    """The value of a Rust string literal's contents, as `mtg-tools`' `unescape` reads it:
    escaped quotes and backslashes, newlines, tabs, Unicode escapes and line
    continuations."""
    def esc(m):
        e = m.group(1)
        if e.startswith('u{'):
            try:
                return chr(int(e[2:-1], 16))
            except ValueError:
                return ''
        if e.startswith('\n'):
            return ''
        return {'n': '\n', 't': '\t'}.get(e, e)
    return re.sub(r'\\(u\{[0-9a-fA-F]*\}|\n\s*|.)', esc, s)


def citations(names, cards=None):
    """(oracle_id, normalized needle) pairs cited anywhere in the workspace sources.

    With `cards`, a citation counts for every card with the cited name (the ruling!
    macro checks that one of them has the ruling)."""
    all_oids = name_index(cards)
    pat = re.compile(r'ruling!\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"', re.S)
    out = collections.defaultdict(list)
    # The files `mtg-tools rulings-coverage` reads (`ruling_citations`): the engine and the
    # API's tests (mtg-data and mtg-tools mention the macro in docs and their own tests).
    files = (glob.glob(os.path.join(ROOT, 'crates/mtg-engine/**/*.rs'), recursive=True)
             + glob.glob(os.path.join(ROOT, 'crates/mtg-api/tests/**/*.rs'), recursive=True))
    for f in files:
        src = open(f, encoding='utf-8').read()
        if 'ruling!' not in src:
            continue
        for m in pat.finditer(src):
            name = unescape(m.group(1)).lower()
            oids = all_oids.get(name) or ([names[name]] if name in names else [])
            needle = unescape(m.group(2)).replace('\n', ' ')
            for oid in oids:
                out[oid].append(normalize(needle))
    return out


def exemptions(names, cards=None):
    """(oracle_ids of the named card, normalized needle, file) for every line of
    docs/rulings-exemptions/*.tsv. A line exempts the rulings of its card whose text
    contains the needle, as `mtg-tools rulings-coverage` reads it; a needle is distinctive
    within one card's rulings, not globally, so it isn't applied to other cards' texts."""
    all_oids = name_index(cards)
    out = []
    for f in sorted(glob.glob(os.path.join(ROOT, 'docs/rulings-exemptions/*.tsv'))):
        for line in open(f, encoding='utf-8'):
            if line.startswith('#') or not line.strip():
                continue
            p = line.rstrip('\n').split('\t')
            if len(p) >= 2:
                oids = all_oids.get(p[0].lower()) or ([names[p[0].lower()]] if p[0].lower() in names else [])
                out.append((oids, normalize(p[1]), f))
    return out


def exempt_texts(names, cards, texts):
    """The ruling texts the exemption lines cover: a text of the named card containing
    the line's needle (shared texts are then exempt on every card that has them)."""
    out = set()
    for oids, needle, _ in exemptions(names, cards):
        for o in oids:
            for t in texts.get(o, ()):
                # An empty needle names only a blank ruling (one with no text at all).
                if (needle in normalize(t)) if needle else not normalize(t):
                    out.add(t)
    return out


def status_fn(names, cards, texts):
    cites = citations(names, cards)
    ex = exempt_texts(names, cards, texts)

    def status(oids, text):
        n = normalize(text)
        if any(c in n for o in oids for c in cites.get(o, ())):
            return 'CITED'
        if text in ex:
            return 'EXEMPT'
        if all(deferred(cards[o]) for o in oids):
            return 'DEFERRED'
        return 'OPEN'
    return status


def main():
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return
    cards, names, batches, oos, texts, n_all = plan()
    status = status_fn(names, cards, texts)
    cmd = args[0]
    if cmd == 'summary':
        c = collections.Counter(status(os_, t) for b in batches.values() for _, t, os_ in b)
        tot = sum(c.values())
        print(f'ruling texts {tot} in {len(batches)} batches: CITED {c["CITED"]} ({100 * c["CITED"] / tot:.1f}%), '
              f'EXEMPT {c["EXEMPT"]}, OPEN {c["OPEN"]}, DEFERRED (digital-only, sticker sheets and their cards, not legal anywhere, dexterity cards, face-down draft cards) {c["DEFERRED"]}; '
              f'excluded {n_all - tot} texts found only on Contraptions, host/augment cards, tokens or emblems '
              f'({len(oos)} (card, text) pairs on out-of-scope cards)')
        # The same line `mtg-tools rulings-coverage` prints; crates/mtg-tools/tests compares them.
        print(f'rulings: texts={tot} cited={c["CITED"]} exempt={c["EXEMPT"]} open={c["OPEN"]} '
              f'deferred={c["DEFERRED"]} excluded={n_all - tot}')
    elif cmd == 'list':
        for bid, b in batches.items():
            c = collections.Counter(status(os_, t) for _, t, os_ in b)
            keys = sorted({k for k, _, _ in b})
            print(f'{bid}\ttexts {len(b)}\topen {c["OPEN"]}\t{"; ".join(keys)[:150]}')
    elif cmd == 'show':
        bid = args[1]
        only_open = '--open' in args
        out = []
        for key, t, os_ in batches[bid]:
            st = status(os_, t)
            if only_open and st != 'OPEN':
                continue
            names_ = [cards[o]['name'] for o in os_]
            more = f' (+{len(names_) - 60} more)' if len(names_) > 60 else ''
            out.append({'group': key, 'ruling': t, 'status': st,
                        'cards': names_[:60] + ([more.strip()] if more else [])})
        print(json.dumps(out, indent=1, ensure_ascii=False))
    elif cmd == 'open':
        # The first card of the wanted sets carries the text (the data has one printing's set).
        found = []
        for bid, b in batches.items():
            for _, t, os_ in b:
                on = [cards[o] for o in os_ if not args[1:] or cards[o].get('set') in args[1:]]
                if on and status(os_, t) == 'OPEN':
                    found.append((min(c['name'] for c in on), bid, t))
        for name, bid, t in sorted(found):
            print(f'{name}\t{bid}\t{t}')
        print(f'{len(found)} open texts', file=sys.stderr)
    elif cmd == 'card':
        oid = names.get(args[1].lower())
        if not oid:
            sys.exit(f'unknown card {args[1]!r}')
        for bid, b in batches.items():
            for _, t, os_ in b:
                if oid in os_:
                    print(f'{status(os_, t):6} {bid}  {t}')
    else:
        sys.exit(__doc__)


if __name__ == '__main__':
    main()

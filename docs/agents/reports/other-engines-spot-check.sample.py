"""Draws the sample of the other-engines spot check (docs/agents/items/other-engines-spot-check.md).

Run from anywhere in a clone whose history reaches START; writes target/other-engines-spot-check.sample.json.
Everything is read from the pinned commit, so the draw doesn't change as the branch moves.

Strata: 60 tests of part 2 (Magic Online's patch notes, other_engines_mtgo_*.rs), 20 of part 1
(gorge-compliance's bugs of XMage, other_engines_xmage_*.rs), 8 more of part 1 (those of Forge,
other_engines_forge.rs, which the item doesn't name), and 20 rows of the index called "covered".
A test comes with every row of the index that names it. The test's name is kept apart
(`test`, `refs`): `--blind` prints the rows without them, for the reader who writes down what the
engine must do before opening the test."""
import json, os, random, re, subprocess, sys
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))  # the repo root
START = 'dcf4e311'  # the audited commit (Dec 25)
SEED = 20261225
T = 'crates/mtg-engine/tests/rulings/'
INDEX = 'docs/other-engines/index.tsv'


def show(path):
    return subprocess.run(['git', 'show', f'{START}:{path}'], capture_output=True, check=True).stdout.decode()


def tests_in(file):
    """The names of a file's #[test] functions, in order."""
    lines, names = show(T + file).split('\n'), []
    for i, l in enumerate(lines):
        if l.strip().startswith('#[test]'):
            for j in range(i + 1, min(i + 6, len(lines))):
                m = re.match(r'\s*(?:pub\s+)?fn\s+(\w+)', lines[j])
                if m:
                    names.append(m.group(1))
                    break
    return [(file, n) for n in names]


files = [f.split('/')[-1] for f in subprocess.run(
    ['git', 'ls-tree', '--name-only', START, T], capture_output=True, check=True).stdout.decode().split()]
files = sorted(f for f in files if f.startswith('other_engines_'))
rows = [dict(zip(('source', 'link', 'cards', 'status', 'ref', 'note'), l.split('\t')), line=i + 1)
        for i, l in enumerate(show(INDEX).split('\n')) if i and l.strip()]
naming = {}  # (file, test) -> the rows that name it
for r in rows:
    for ref in r['ref'].split(';'):
        m = re.match(r'\s*tests/rulings/(\w+\.rs)::(\w+)\s*$', ref)
        if m:
            naming.setdefault(m.groups(), []).append(r)

pools = {
    'mtgo': [t for f in files if f.startswith('other_engines_mtgo') for t in tests_in(f)],
    'xmage': [t for f in files if f.startswith('other_engines_xmage') for t in tests_in(f)],
    'forge': [t for f in files if f == 'other_engines_forge.rs' for t in tests_in(f)],
}
covered = [r for r in rows if r['status'] == 'covered']
sizes = {'mtgo': 60, 'xmage': 20, 'forge': 8, 'covered': 20}

R = random.Random(SEED)
out = []
for s in ('mtgo', 'xmage', 'forge'):
    for i, (f, n) in enumerate(R.sample(pools[s], sizes[s])):
        out.append({'id': f'{s}-{i + 1:02d}', 'stratum': s, 'file': f, 'test': n,
                    'rows': naming.get((f, n), [])})
for i, r in enumerate(R.sample(covered, sizes['covered'])):
    out.append({'id': f'covered-{i + 1:02d}', 'stratum': 'covered', 'rows': [r]})

os.makedirs('target', exist_ok=True)
json.dump(out, open('target/other-engines-spot-check.sample.json', 'w'), indent=1, ensure_ascii=False)
if '--blind' in sys.argv:
    for x in out:
        print(f"== {x['id']}")
        for r in x['rows']:
            print(f"  [{r['line']}] {r['source']} {r['link']} | {r['cards']} | {r['status']} | {r['note']}")
else:
    print('pools', {s: len(p) for s, p in pools.items()}, 'covered', len(covered), 'rows', len(rows))
    print('drawn', {s: sum(x['stratum'] == s for x in out) for s in sizes},
          'tests no row names', [x['id'] for x in out if not x['rows']])

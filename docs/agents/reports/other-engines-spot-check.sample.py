"""Draws the sample of the other-engines spot check (docs/agents/items/other-engines-spot-check.md).

Run from anywhere in a clone whose history reaches START; writes target/other-engines-spot-check.sample.json.
Everything is read from the pinned commit, so the draw doesn't change as the branch moves.

Strata: 60 tests of part 2 (Magic Online's patch notes, other_engines_mtgo_*.rs), 20 of part 1
(gorge-compliance's bugs of XMage, other_engines_xmage_*.rs), 8 more of part 1 (those of Forge,
other_engines_forge.rs, which the item doesn't name), and 20 rows of the index called "covered".
A test comes with every row of the index that names it. The test's name is kept apart
(`test`, `refs`): `--blind` prints the rows without them, for the reader who writes down what the
engine must do before opening the test. `--later` prints the draws made after this sample instead:
the second sample, the batches in which the rest was read, and the sample of the corrected tests."""
import json, os, random, re, subprocess, sys
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))  # the repo root
START = 'dcf4e311'  # the audited commit (Dec 25)
SECOND, THIRD = 'ba2f252e', 'f7c391e2'  # the commits the later samples were drawn from
SEED = 20261225
T = 'crates/mtg-engine/tests/rulings/'
INDEX = 'docs/other-engines/index.tsv'


def show(path, commit=START):
    return subprocess.run(['git', 'show', f'{commit}:{path}'], capture_output=True, check=True).stdout.decode()


def tests_in(file, commit=START):
    """The names of a file's #[test] functions, in order."""
    lines, names = show(T + file, commit).split('\n'), []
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


def index(commit=START):
    """The rows of the index, and (file, test) -> the rows that name it."""
    rows = [dict(zip(('source', 'link', 'cards', 'status', 'ref', 'note'), l.split('\t')), line=i + 1)
            for i, l in enumerate(show(INDEX, commit).split('\n')) if i and l.strip()]
    naming = {}
    for r in rows:
        for ref in r['ref'].split(';'):
            m = re.match(r'\s*tests/rulings/(\w+\.rs)::(\w+)\s*$', ref)
            if m:
                naming.setdefault(m.groups(), []).append(r)
    return rows, naming


rows, naming = index()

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


def later():
    """The later draws: name -> tests (or rows of the index), in the order they were read."""
    drawn = {x['test'] for x in out if x['stratum'] != 'covered'}
    mtgo = [f'other_engines_mtgo_{n}.rs' for n in range(1, 9)]
    part_1 = ['other_engines_xmage_1.rs', 'other_engines_xmage_2.rs', 'other_engines_forge.rs']
    draws = {}

    def left(files, commit):
        """The tests that a row names and no draw had yet."""
        named = index(commit)[1]
        return [t for f in files for t in tests_in(f, commit) if t[1] not in drawn and t in named]

    second = random.Random(20261226).sample(left(mtgo, SECOND), 60)
    draws['second'] = [n for _, n in second]
    drawn |= set(draws['second'])
    rest = []
    for files, seed in ((mtgo, 20261227), (part_1, 20261228)):
        tests = left(files, THIRD)
        random.Random(seed).shuffle(tests)
        rest += [n for _, n in tests]
    random.Random(20261230).shuffle(rest)
    for b in range(7):
        draws[f'batch {b + 1}'] = rest[29 * b:29 * b + 29]
    first = {(x['rows'][0]['source'], x['rows'][0]['link'], x['rows'][0]['cards'])
             for x in out if x['stratum'] == 'covered'}
    older = [r for r in index(THIRD)[0] if r['status'] == 'covered' and r['source'] != 'gorge-diagnosed'
             and (r['source'], r['link'], r['cards']) not in first]
    draws['batch 8, covered rows'] = [f"{r['link']} {r['cards']}" for r in random.Random(20261229).sample(older, 40)]
    # By their names at START: two_halves_of_a_legend_that_both_die_need_no_choice is called
    # two_halves_of_a_legend_can_both_die_as_the_legend_rule_applies now.
    every = [n for f in mtgo + part_1 for _, n in tests_in(f)]
    draws['corrected tests'] = random.Random(20261231).sample(every, 60)
    return draws


if '--later' in sys.argv:
    for name, tests in later().items():
        print(f'== {name}: {len(tests)}', *tests, sep='\n  ')
    sys.exit()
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

"""Draws judge audit 3's sample (docs/agents/items/judge-audit-3.md): 200 tests and spares.

Run from anywhere in a clone whose history reaches BASE; writes target/judge-audit-3.sample.json.
Everything is read from the pinned commits, so the draw doesn't change as the branch moves."""
import json, os, random, re, subprocess
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))  # the repo root
START = 'f20bd74c'  # the audited commit (Dec 24)
BASE = 'ef540ad'    # judge audit 2's start commit (Dec 2): a test "written since Dec 2" isn't in it
SEED = 20261224
T = 'crates/mtg-engine/tests/'

def git(*a, data=None):
    return subprocess.run(['git', *a], input=data, capture_output=True, check=True).stdout

def load(commit):
    files = [f for f in git('ls-tree', '-r', '--name-only', commit, T).decode().split() if f.endswith('.rs')]
    out = git('cat-file', '--batch', data='\n'.join(f'{commit}:{f}' for f in files).encode() + b'\n')
    res, pos = {}, 0
    for f in files:
        nl = out.index(b'\n', pos)
        size = int(out[pos:nl].split()[2])
        res[f] = out[nl + 1:nl + 1 + size].decode()
        pos = nl + 2 + size
    return res

def tests_in(src):
    """(name, body) of every #[test] fn; the body runs to the next #[test] or the end of the file."""
    lines, marks = src.split('\n'), []
    for i, l in enumerate(lines):
        if l.strip().startswith('#[test]'):
            for j in range(i + 1, min(i + 6, len(lines))):
                m = re.match(r'\s*(?:pub\s+)?fn\s+(\w+)', lines[j])
                if m:
                    marks.append((m.group(1), i))
                    break
    ends = [i for _, i in marks[1:]] + [len(lines)]
    return [(n, '\n'.join(lines[i:e])) for (n, i), e in zip(marks, ends)]

start, base = load(START), load(BASE)
at_base = {n for s in base.values() for n, _ in tests_in(s)}

# Tests of audits 1 and 2, and the two audit 2 found wrong under the names their fixes gave them.
audited = {('r608_002f_planned_actions.rs', 'a_card_put_into_exile_instead_of_onto_the_battlefield_was_still_returned'),
           ('m_magnetic_web.rs', 'a_creature_given_a_magnet_counter_after_it_resolves_must_block')}
for a in ('judge-audit-1.json', 'judge-audit-2.json'):
    audited |= {(x['file'].split('/')[-1], x['test']) for x in json.loads(git('show', f'{START}:docs/agents/reports/{a}'))}

every = [(f, n, b) for f in sorted(start) for n, b in tests_in(start[f])
         if (f.split('/')[-1], n) not in audited]
# Written since Dec 2: no test of that name existed at BASE (a test that only moved isn't new).
fresh = [x for x in every if x[1] not in at_base]

# Register entries a worker decided, not the user: the section of docs/DECISIONS.md that says so,
# interpretations only (a policy for a player's choice or a known deviation has no answer in the
# rules), less those the user has answered since (docs/agents/items/user-decisions-dec23.md, rows
# B and 56b).
section, by_worker = '', set()
for l in git('show', f'{START}:docs/DECISIONS.md').decode().split('\n'):
    if l.startswith('## '):
        section = l[3:]
    m = re.match(r'- \*\*`([^`]+)`\*\*', l)
    if m and section == 'Decided by the coordinator or a worker':
        by_worker.add(m.group(1))
kinds, cur = {}, ''
for f in git('ls-tree', '--name-only', START, 'docs/interpretations/').decode().split():
    for l in git('show', f'{START}:{f}').decode().split('\n'):
        m = re.match(r'## ([a-z0-9-]+):', l)
        cur = m.group(1) if m else cur
        m = re.match(r'- Kind: (\w+)', l)
        if m:
            kinds[cur] = m.group(1)
by_worker = {i for i in by_worker if kinds[i] == 'interpretation'}
by_worker -= {'castability-is-optimistic', 'exiled-cards-copied-only-while-in-exile'}

def entries(body):
    return {i for c in re.findall(r'interp!\(([^)]*)\)', body) for i in re.findall(r'"([^"]+)"', c)}

def dir_of(x):
    return x[0][len(T):].split('/')[0]

def name_of(x):
    return x[0].split('/')[-1]

def is_m(x):
    return dir_of(x) == 'cards' and name_of(x).startswith('m_')

register = [x for x in fresh if entries(x[2]) & by_worker and dir_of(x) != 'properties' and not is_m(x)]
pinned = {x[:2] for x in register}
rest = [x for x in fresh if x[:2] not in pinned]
pools = {
    'manual': [x for x in every if is_m(x)],
    # Interaction rulings rather than restatements, as in audit 2: one or two `ruling!` lines.
    'rulings': [x for x in rest if dir_of(x) == 'rulings' and 1 <= x[2].count('ruling!(') <= 2],
    'cr': [x for x in rest if dir_of(x) == 'cr'],
    'vg': [x for x in rest if dir_of(x) == 'cards' and re.match(r'vg\d', name_of(x))],
}
sizes = {'manual': 130, 'rulings': 30, 'cr': 15, 'vg': 15, 'register': 10}
spares = {'manual': 10, 'rulings': 6, 'cr': 6, 'vg': 5, 'register': 6}

R = random.Random(SEED)
drawn = {s: R.sample(pools[s], sizes[s] + spares[s]) for s in pools}
# Ten different readings: in random order, a test is taken when it pins an entry not drawn yet.
drawn['register'], seen = [], set()
for x in R.sample(register, len(register)):
    new = (entries(x[2]) & by_worker) - seen
    if new and len(drawn['register']) < sizes['register'] + spares['register']:
        seen |= entries(x[2]) & by_worker
        drawn['register'].append(x)

print('tests at START', sum(len(tests_in(s)) for s in start.values()), 'fresh', len(fresh), 'worker entries', len(by_worker))
print('pools', {s: len(p) for s, p in pools.items()}, 'register', len(register))

def case_names(body):
    """The names of a table-driven test's cases, where its table is one of the two usual shapes:
    `cases(&[("Card", |t, n| {..}), ..])` and `rows(&[("Card", ..), ..], ..)` or `rows(&["Card", ..], ..)`."""
    names = re.findall(r'\(\s*"((?:[^"\\]|\\.)+)",\s*(?:&?\w+,\s*)*\|', body)
    m = re.search(r'\brows\(\s*&\[(.*?)\n?\s*\],\s*\|', body, re.S)
    if not names and m:
        rows = m.group(1)
        names = re.findall(r'(?:^|\n)\s*\(\s*"((?:[^"\\]|\\.)+)"', rows) or re.findall(r'"((?:[^"\\]|\\.)+)"', rows)
    return names

short = {'manual': 'm', 'rulings': 'rul', 'cr': 'cr', 'vg': 'vg', 'register': 'reg'}
out = []
for s, xs in drawn.items():
    for i, (f, n, b) in enumerate(xs):
        rec = {'id': f'{short[s]}-{i + 1:03d}', 'stratum': s, 'spare': i >= sizes[s], 'file': f, 'test': n}
        # A test with several cases (a table or a loop over cards) is audited on cases taken in random
        # order: the first, then the next ones while there are fewer than four questions. By name
        # where the table's shape is known, else by their number in the source, from 1.
        cases = case_names(b)
        if len(cases) > 1:
            rec['cases'] = R.sample(cases, len(cases))
        rec['case_numbers'] = R.sample(range(1, 41), 40)
        if s == 'register':
            rec['entries'] = sorted(entries(b) & by_worker)
        out.append(rec)
os.makedirs('target', exist_ok=True)
json.dump(out, open('target/judge-audit-3.sample.json', 'w'), indent=1)
print(len([r for r in out if not r['spare']]), 'drawn,', len([r for r in out if r['spare']]), 'spares')

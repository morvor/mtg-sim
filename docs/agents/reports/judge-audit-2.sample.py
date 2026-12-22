import subprocess, re, json, random, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))  # the repo root
START='ef540ad'
def sh(c): return subprocess.run(c,shell=True,capture_output=True,text=True).stdout
a1=json.load(open('docs/agents/reports/judge-audit-1.json'))
a1set={(x['file'].split('/')[-1],x['test']) for x in a1}
def tests_in(path, src=None):
    if src is None: src=sh(f'git show {START}:{path}')
    out=[];lines=src.split('\n')
    for i,l in enumerate(lines):
        if l.strip().startswith('#[test]'):
            for j in range(i+1,min(i+6,len(lines))):
                m=re.match(r'\s*(?:pub\s+)?fn\s+(\w+)',lines[j])
                if m: out.append((m.group(1),i));break
    return out,lines
def body(lines,start):
    # from start to next #[test] or EOF
    for k in range(start+1,len(lines)):
        if lines[k].strip().startswith('#[test]'): return '\n'.join(lines[start:k])
    return '\n'.join(lines[start:])
# Boundary, pinned: at the draw, `git log --format=%h --since=2026-11-05 --reverse ef540ad | head -1`
# gave c145ac35 (Nov 5, 18:30 UTC) and the pool started at its parent, 8f52b7e2 (18:21). On this
# merge-heavy history the --since walk doesn't start at midnight, and its first commit has changed
# since (62a37bc3 at the review), which changes the pool; the pinned commits reproduce the draw.
base='c145ac35'
basep='8f52b7e2'
added=sh(f"git diff --diff-filter=A --name-only {basep} {START}").split()
def pool(dirn):
    res=[]
    for f in sorted(added):
        if f.startswith(f'crates/mtg-engine/tests/{dirn}/') and f.endswith('.rs'):
            ts,lines=tests_in(f)
            for n,i in ts:
                if (f.split('/')[-1],n) in a1set: continue
                res.append((f,n,body(lines,i)))
    return res
rul=pool('rulings'); cr=pool('cr')
# engine-audit-1 tests: test fns added in its commits
ea=set()
for c in sh(f"git log --format=%h --grep='^engine-audit-1/' {START}").split():
    d=sh(f"git show {c} --format= -U0 -- 'crates/mtg-engine/tests/'")
    cur=None;prev=False
    for l in d.split('\n'):
        if l.startswith('+++ b/'): cur=l[6:];prev=False;continue
        if l.startswith('+') and '#[test]' in l: prev=True;continue
        if prev and l.startswith('+'):
            m=re.match(r'\+\s*(?:pub\s+)?fn\s+(\w+)',l)
            if m: ea.add((cur,m.group(1)));prev=False
eap=[]
for f,n in sorted(ea):
    ts,lines=tests_in(f)
    for nn,i in ts:
        if nn==n and (f.split('/')[-1],n) not in a1set: eap.append((f,n,body(lines,i)))
print('pools',len(rul),len(cr),len(eap),'base',base)
# prefer interaction rulings: tests with 1-2 ruling! citations (not table-driven restatements)
def interaction(b):
    k=b.count('ruling!(')
    return 1<=k<=2
rulp=[x for x in rul if interaction(x[2])]
print('rulings interaction pool',len(rulp))
R=random.Random(20261109)
eaf={(f,n) for f,n,_ in eap}
crp=[x for x in cr if (x[0],x[1]) not in eaf]
rulp=[x for x in rulp if (x[0],x[1]) not in eaf]
s_r=R.sample(rulp,25); s_c=R.sample(crp,12); s_e=R.sample(eap,10)
# manual: every m_ file
man=[]
for f in sorted(sh(f"git ls-tree --name-only {START} crates/mtg-engine/tests/cards/").split()):
    if f.split('/')[-1].startswith('m_'):
        ts,_=tests_in(f); man.append((f,[n for n,_ in ts]))
out=[]
for i,(f,ns) in enumerate(man): out.append({'id':f'm-{i+1:03d}','stratum':'manual','file':f,'tests':ns})
for st,s in (('rulings',s_r),('cr',s_c),('engine-audit',s_e)):
    for i,(f,n,_) in enumerate(s): out.append({'id':f'{st}-{i+1:02d}','stratum':st,'file':f,'tests':[n]})
json.dump(out,open('target/judge-audit-2.sample.json','w'),indent=1)
print(len(out), sum(1 for x in man if len(x[1])>1),'manual files with >1 test')

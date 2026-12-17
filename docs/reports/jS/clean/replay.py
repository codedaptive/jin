"""Compare actual saved test identities over 200 historical path changes."""
import collections, json, os, pathlib, sqlite3, subprocess, sys

project=sys.argv[1]
root=pathlib.Path(project).resolve()
def record(mode):
    db=next(pathlib.Path(f'{project}-{mode}-state').glob('*.db'))
    store=sqlite3.connect(f'file:{db}?mode=ro',uri=True)
    assert store.execute('pragma integrity_check').fetchone()==('ok',)
    rows=[tuple(r) for data, in store.execute('select data from input_blocks order by id') for r in json.loads(data)]
    sets={d:set(json.loads(m)) for d,m in store.execute('select * from input_sets')}
    links={(s,o,k):sets[d] for s,o,k,d in store.execute('select * from input_links')}
    cases={t:(k,outcome) for t,k,outcome in store.execute('select test,key,outcome from observations order by time')}
    inventory={t for data, in store.execute('select tests from inventory') for t in json.loads(data)[0]}
    assert set(cases)==inventory and cases, (len(cases),len(inventory))
    contents=collections.defaultdict(set)
    samples=collections.Counter()
    outcomes={}
    unique=set()
    for test,(key,outcome) in cases.items():
        outcomes[test]=outcome
        direct=links['test',test,key]
        unique.add(id(direct))
        expanded=set(direct)
        for i in direct:
            kind,name,h=rows[i]
            if kind=='group':expanded.update(links['group',name,h])
        for i in expanded:
            kind,name,h=rows[i]
            samples[kind]+=1
            if kind in ('wt','stat','list'):contents[kind,name].add(test)
    for (kind,p),tests in list(contents.items()):
        if kind=='wt':
            try:q=str((root/p).resolve().relative_to(root))
            except (OSError,ValueError):continue
            if q!=p:contents[kind,q].update(tests)
    size=sum(f.stat().st_size for f in db.parent.glob('*.db*') if not f.name.endswith('shm'))
    print(mode,len(cases),'tests',len(unique),'sets',collections.Counter(outcomes.values()),size,'bytes',samples)
    return contents,outcomes

a,ao=record('old')
b,bo=record('new')
assert ao.keys()==bo.keys()
print('verdict differences',[(t,x,bo[t]) for t,x in ao.items() if x!=bo[t]][:10])
history=subprocess.check_output(['git','-C',project,'log','-200','--pretty=format:@@%H','--name-status','--no-renames'],text=True)
diffs=[part.strip().splitlines() for part in history.split('@@')[1:]]
assert len(diffs)==200
totals=[0,0,0,0]
with open(project+'-commits.tsv','w') as out:
    print('commit','case','file','missing','extra',sep='\t',file=out)
    for sha,*edits in diffs:
        changed=set()
        for edit in edits:
            if not edit:continue
            status,path=edit.split('\t',1)
            changed.add(('wt',path))
            if status in ('A','D','T'):
                changed.add(('stat',path))
                changed.add(('list',os.path.dirname(path)))
        x,y=[set().union(*(index.get(path,()) for path in changed)) for index in (a,b)]
        fields=list(map(len,[x,y,x-y,y-x]))
        totals=[u+v for u,v in zip(totals,fields)]
        print(sha,*fields,sep='\t',file=out)
        if x-y:print('omission',sha,len(x-y),sorted(x-y)[:3])
print('totals',totals,'means',[v/200 for v in totals])
for kind in ['wt','stat','list']:
    missing=[(p,len(t-b.get((k,p),set()))) for (k,p),t in a.items() if k==kind and t-b.get((k,p),set())]
    print(kind,'lost paths',len(missing), 'sample',missing[:5])
assert totals[2]==0 and ao==bo

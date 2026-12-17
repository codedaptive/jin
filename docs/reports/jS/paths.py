import json,pathlib,sqlite3,collections,sys
def inspect(mode):
    db=next(pathlib.Path(mode+'-state').glob('*.db'))
    con=sqlite3.connect(f"file:{db}?mode=ro&immutable=1",uri=True)
    rows=[tuple(r) for data, in con.execute('select data from input_blocks order by id') for r in json.loads(data)]
    byset={key:set(json.loads(members)) for key,members in con.execute('select * from input_sets')}
    links={(t,n,k):byset[s] for t,n,k,s in con.execute('select * from input_links')}
    checked={}
    out={}
    for test,key in con.execute('select test,key from observations order by time'):
        direct=links['test',test,key]
        if id(direct) not in checked:
            allrows=set(direct)
            for i in direct:
                k,n,h=rows[i]
                if k=='group':allrows.update(links['group',n,h])
            checked[id(direct)]={p:tuple(sorted(rows[i][0] for i in allrows if rows[i][1]==p)) for p in ['lib/dan','lib/dan/paths']}
        out[test]=checked[id(direct)]
    return out
a=inspect('dan-old')
b=inspect(sys.argv[1])
for path in ['lib/dan','lib/dan/paths']:
    diff=collections.Counter((a[t][path],b[t][path]) for t in a if 'stat' in a[t][path] and 'stat' not in b[t][path])
    print(path,diff)

import json,os,collections,random,statistics as st
O=os.environ['TEST_OUT']; al=[json.loads(l) for l in open(O+'/main.jsonl')]; cnt=json.load(open(O+'/counted.json'))
L=list({(r['project'],r['task'],r['arm'],r['rep']):r for r in al}.values())
def ok(r,parts=None,anyb=False):
    l=set(r['lines']); return (anyb or not(r['broken'] and r['attempt']==2)) and 'works ok' in l and all(f'{p} ok' in l for p in cnt[r['project']+'/'+r['task']])
D=[r for r in L if r['task'] not in('near','none')]
print(len(L),collections.Counter((r['arm'],r['rep']) for r in D))
by=collections.defaultdict(lambda: collections.defaultdict(list))
for r in D: by[r['project']+'/'+r['task']][r['arm']].append(ok(r))
P=sorted({t.split('/')[0] for t in by})
d={p:(sum(sum(by[t]['b'])-sum(by[t]['a']) for t in by if t.startswith(p+'/')),sum(3 for t in by if t.startswith(p+'/'))) for p in P}
print('per project b-a',d); tot=lambda ps:100*sum(d[p][0] for p in ps)/sum(d[p][1] for p in ps)
print(tot(P),'leave one out',min(tot([q for q in P if q!=p]) for p in P),max(tot([q for q in P if q!=p]) for p in P))
w=sum(sum(x['b'])>sum(x['a']) for x in by.values()); l=sum(sum(x['b'])<sum(x['a']) for x in by.values()); print('tasks b better',w,'worse',l,'same',len(by)-w-l)
print('c with broken counted as they are', sum(ok(r,anyb=True) for r in D if r['arm']=='c'))
zero=[t for t,x in by.items() if not any(sum(x.values(),[]))]; print('nobody right',len(zero),zero)
part=collections.defaultdict(lambda:[0,0])
for r in D:
    if r['arm'] in 'bc':
        for p in cnt[r['project']+'/'+r['task']]:
            k=part[f"{r['project']}/{r['task']}.{p}"]; k[1]+=1; k[0]+=f'{p} ok' in r['lines']
print('parts never kept with all in view',[k for k,v in part.items() if v[0]==0]); print('parts kept overall b,c',sum(v[0] for v in part.values()),sum(v[1] for v in part.values()))
st_=json.load(open(O+'/stored.json')); big={p for p in st_ if st_[p]['notes']>25}
for a in 'ab':
    x=[c for r in L if r['arm']==a and r['project'] in big for c in r.get('chosen',[]) if c[0]=='prompt']; print(a,'server chose',sum('v' in c[1] for c in x),'of',len(x),'prompts in projects over 25 notes')
print('near other',[(r['project'],r['arm'],r['lines']) for r in L if r['task']=='near' and r['lines']!=['right']])
print('denied',collections.Counter(x for r in L for x in r['denied']),'mem',{str(r['memory']) for r in L},'servers',collections.Counter((r['arm'],tuple(r['servers'])) for r in L))

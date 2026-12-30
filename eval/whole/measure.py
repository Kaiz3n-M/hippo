# ruff: noqa
from lib import *
from concurrent.futures import ThreadPoolExecutor
import statistics as S
T={t['task_id']:t for t in map(json.loads,open(K+'sdebench/data/tasks.jsonl'))}
P="Bug report:\n\n{}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."
own={}
for s in re.split(r'(?m)^## ',open(K+'sdebench/live/stored.md').read())[1:]:
    own[s.split('\n')[0]]=[' '.join(t.split()) for i,d,t in re.findall(r'(?m)^- #(\d+) (2026-\d\d-\d\d) (.*)$',s)]
need=[q for d in ('together','together2') for q in json.load(open(K+d+'/blind.json'))['queries'] if q['is']!='task']
def one(j):
    b,n=j; db=f'{W}/st/{b}.{n}.db'; c=sqlite3.connect(f'file:{db}?mode=ro',uri=True)
    M={i:(' '.join(t.split()),a) for i,t,a in c.execute('SELECT id,text,created_at FROM memories WHERE superseded_by IS NULL')}; c.close()
    mine={i for i,(t,_) in M.items() if t in own[b]}; q=P.format(T[b]['bug_report']); R={'b':b,'n':n,'live':len(M),'own':len(mine)}
    tag=f'{b}.{n}'
    h,_=home(tag+'o',db); so=start(OLD,h,1,'boltons')[0]; po=run(OLD,h,'prompt','boltons',q)
    h2,_=home(tag+'f',db); sn=start(NEW,h2,1,'boltons')[0]; pn=run(NEW,h2,'prompt','boltons',q)
    h3,k=home(tag+'w',db,24000); sw=start(NEW,h3,k,'boltons',24000); pw=run(NEW,h3,'prompt','boltons',q); w=''.join(sw)
    R|={'off same':so==sn and po==pn,'parts':sum(bool(x) for x in sw),'most':max(map(len,sw)),'whole':'notes that hold for this project' in w,'above same':sw[0]==so and pw==po and not any(sw[1:])}
    v=lambda t:len(ids(t)&mine)/len(mine)
    R|={'today':(v(so),v(so+po),len(so),len(po)),'all':(v(w),v(w+pw),len(w),len(pw)),'missing':sorted(set(M)-ids(w))[:5] if R['whole'] else []}
    pt=re.search(r'look at them again: (.*)\)',pw); named={int(x) for x in re.findall(r'\d+',pt[1])} if pt else set()
    R['point']=(named<=ids(w), named|ids(pw)==ids(po))
    # Reckoned here: an index of all, and the newest up to a budget.
    line=lambda i:len(f'#{i} {M[i][0]}\n'); o=sorted(M,key=lambda i:(-M[i][1],-i))
    R['index']=sum(min(line(i),66) for i in M)
    for nm,cap in (('one hook',9500),('3000t',8100),('8000t',21600),('24000t',64800)):
        u=0;got=set()
        for i in o:
            if u+line(i)<=cap: u+=line(i);got.add(i)
        R[nm]=(len(got&mine)/len(mine),u)
    for x in (h,h2,h3): shutil.rmtree(x)
    return R
def none(j):
    k,(q,n)=j; db=f'{TOG}/neg/none.plain.db' if n==320 else f'{W}/st/boltons-budget-001.{n}.db'; r=[]
    for bin,bud in ((OLD,0),(NEW,24000)):
        h,m=home(f'z{k}{bud}',db,bud); s=''.join(start(bin,h,m,'boltons',bud)) if k==0 or bud else ''; r.append((len(s),len(run(bin,h,'prompt','boltons',q['q'])))); shutil.rmtree(h)
    return q['is'],n,r
if __name__=='__main__':
    J=[(b,n) for n in (50,320,1000) for b in sorted(own)]+[(sorted(own)[0],5000)]
    with ThreadPoolExecutor(3) as e: R=list(e.map(one,J)); Z=list(e.map(none,enumerate([(q,n) for n in (50,320) for q in need[::2]])))
    json.dump([R,Z],open(W+'/m.json','w')); print('done')

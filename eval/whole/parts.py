# ruff: noqa
"""The parts of what was settled (together, both sets) that are in view, among 320 notes, before the prompt and with it."""
from lib import *
from concurrent.futures import ThreadPoolExecutor
import statistics as S
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/../together'); sys.dont_write_bytecode=True
from marks import MARKS,SECOND
from build import cut
def job(j):
    d,m,q=j; db=f'{W}/st/{d}.320.db'; r=[]
    for bin,b in ((OLD,0),(NEW,24000)):
        h,k=home(f"{d}{q['id']}{b}",db,b); s=''.join(start(bin,h,k,'proj',b)); p=run(bin,h,'prompt','proj',q['q']); shutil.rmtree(h)
        if q['is']=='task':
            parts=m[q['chat']][q['decision']][0]; f=lambda t:sum(bool(set(x)&ids(t)) for x in parts)/len(parts); r.append((f(s),f(s+p),len(s),len(p)))
        else: r.append((0,0,len(s),len(p)))
    return d,q['is'],r
J=[]
for d,m in (('together',MARKS),('together2',SECOND)):
    src=f'{K}{d}/small.db'; c=sqlite3.connect(f'file:{src}?mode=ro',uri=True); o={i for v in m.values() for _,x in v for i in x}; T={i:' '.join(t.split()) for i,t in c.execute('select id,text from memories')}
    cut(src,f'{W}/st/{d}.320.db',{T[i] for i in o},320,d); J+=[(d,m,q) for q in json.load(open(K+d+'/blind.json'))['queries']]
with ThreadPoolExecutor(3) as e: R=list(e.map(job,J))
for d in ('together','together2'):
    for k in ('task','open','small'):
        x=[r for a,b,r in R if a==d and b==k]; f=lambda i,j:S.mean(r[i][j] for r in x)
        print(d,k,len(x),f"parts at start {f(0,0):.1%} -> {f(1,0):.1%}, with prompt {f(0,1):.1%} -> {f(1,1):.1%}; start chars {f(0,2):.0f} -> {f(1,2):.0f}; prompt chars {f(0,3):.0f} -> {f(1,3):.0f} ({f(1,3)/max(f(0,3),1)-1:+.0%})")

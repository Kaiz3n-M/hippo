# ruff: noqa
"""Bar 5. Pairs in random order; the control against a copy of itself as well. With --all-notes: all its hooks at once, and until the last is done."""
from lib import *
import statistics as S
COPY=W+'/copy/hippo-mem'; os.makedirs(W+'/copy',exist_ok=True); shutil.copy(OLD,COPY)
def go(b,h,n,bud,sid):
    a=['--all-notes',str(bud)] if bud else []
    t=time.perf_counter(); ps=[]
    for p in range(1,n+1):
        x=subprocess.Popen([b,'hook','session-start','--namespace','boltons',*a,*(['--part',str(p)] if p>1 else [])],cwd=h+'/cwd',env=env(h),stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
        x.stdin.write(json.dumps({'cwd':h+'/cwd','session_id':sid,'source':'startup'})); x.stdin.close(); ps.append(x)
    for x in ps: x.stdout.read(); x.wait()
    return 1e3*(time.perf_counter()-t)
out={}
for n in (50,320,1000,5000):
    db=f'{W}/st/boltons-budget-001.{n}.db'; A=[]
    for tag,b,bud in (('control',OLD,0),('copy',COPY,0),('off',NEW,0),('on',NEW,24000),('on3000',NEW,3000)):
        h,k=home(f't{tag}{n}',db,bud); go(b,h,k,bud,'w'); go(b,h,k,bud,'w2'); A.append((tag,b,h,k,bud))
    rows=[]; r=random.Random(n); loads=[]
    for i in range(80):
        o=list(range(5)); r.shuffle(o); row=[0]*5; loads.append(os.getloadavg()[0])
        for j in o: _,b,h,k,bud=A[j]; row[j]=go(b,h,k,bud,f's{i}')
        rows.append(row)
    m=lambda g,j:S.median(x[j] for x in g); R=random.Random(1)
    print(n,'notes; medians ms',[round(m(rows,j),1) for j in range(5)],f'load {min(loads):.1f}-{max(loads):.1f}')
    for j in (1,2,3,4):
        bs=[R.choices(rows,k=len(rows)) for _ in range(2000)]
        p=sorted(100*(m(g,j)/m(g,0)-1) for g in bs); d=sorted(m(g,j)-m(g,0) for g in bs)
        print('  ',A[j][0],f"{100*(m(rows,j)/m(rows,0)-1):+.1f}% ({p[50]:+.1f} to {p[1949]:+.1f}), {m(rows,j)-m(rows,0):+.1f} ms ({d[50]:+.1f} to {d[1949]:+.1f})",flush=True)

# ruff: noqa
"""Stores of 50, 320 and 1,000 notes for each bug, from those of 'together' by leaving notes out; one of 5,000."""
from lib import *
from concurrent.futures import ThreadPoolExecutor
os.makedirs(W+'/st',exist_ok=True)
own={}
for s in re.split(r'(?m)^## ',open(K+'sdebench/live/stored.md').read())[1:]:
    own[s.split('\n')[0]]=[t for i,d,t in re.findall(r'(?m)^- #(\d+) (2026-\d\d-\d\d) (.*)$',s)]
B=sorted(own)
def cut(src,dst,keep,n,seed):
    if os.path.exists(dst): return
    c=sqlite3.connect(f'file:{src}?mode=ro',uri=True); d=sqlite3.connect(dst+'.t'); c.backup(d); c.close()
    rows=d.execute('SELECT id,text FROM memories WHERE superseded_by IS NULL').fetchall()
    k={i for i,t in rows if ' '.join(t.split()) in keep}; rest=[i for i,_ in rows if i not in k]; random.Random(seed).shuffle(rest)
    k|=set(rest[:n-len(k)]); d.executemany('DELETE FROM memories WHERE id=?',[(i,) for (i,) in d.execute('SELECT id FROM memories').fetchall() if i not in k])
    d.commit(); d.execute('pragma journal_mode=delete'); d.close(); os.rename(dst+'.t',dst)
if __name__=="__main__":
  for b in B:
      keep={' '.join(t.split()) for t in own[b]}
      for n,k in ((50,'plain'),(320,'plain'),(1000,'large')): cut(f'{TOG}/st/{b}.{k}.db',f'{W}/st/{b}.{n}.db',keep,n,b)
  dst=f'{W}/st/{B[0]}.5000.db'
  if not os.path.exists(dst):
      c=sqlite3.connect(f"file:{K}hops/big/stores/quillon-large.db?immutable=1",uri=True)
      x=[(a,t) for a,t in c.execute('SELECT created_at,text FROM memories WHERE superseded_by IS NULL')]; random.Random(2).shuffle(x)
      c=sqlite3.connect(f'file:{TOG}/st/{B[0]}.large.db?mode=ro',uri=True); d=sqlite3.connect(dst+'.t'); c.backup(d); n=d.execute('select count(*) from memories').fetchone()[0]; d.close(); c.close()
      f=dst+'.jsonl'; open(f,'w').writelines(json.dumps({'namespace':'boltons','text':t,'created_at':a})+'\n' for a,t in x[:5000-n])
      h=W+'/h/build'; os.makedirs(h+'/hippo',exist_ok=True); e=env(h); e['HIPPO_DB']=dst+'.t'; e['HIPPO_NO_MODEL']='1'
      r=subprocess.run(['nice',OLD,'import',f],env=e,cwd=h,capture_output=True,text=True); print(r.stdout[-200:],r.stderr[-300:])
      d=sqlite3.connect(dst+'.t'); d.execute('pragma wal_checkpoint(truncate)'); d.execute('pragma journal_mode=delete'); d.close(); os.rename(dst+'.t',dst)
  for n in (50,320,1000,5000):
      f=glob.glob(f'{W}/st/*.{n}.db'); c=[sqlite3.connect(p).execute('select count(*),sum(length(text)) from memories where superseded_by is null').fetchone() for p in f]; print(n,len(f),c[0],c[-1])
  
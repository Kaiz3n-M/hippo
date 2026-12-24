"""python3 -I get.py LIST DATA : download openly licensed datasets, at most 2 GB in all; keep their cards."""
import json,os,sys,time,urllib.error,urllib.request,urllib.parse,concurrent.futures as cf
lst,data=sys.argv[1:3]; CAP=1.05e9; used=[0]
def rq(u): return urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'curl/8'}),timeout=120)
def files(r):
    out=[];u=f"https://huggingface.co/api/datasets/{r}/tree/main?recursive=true&limit=1000"
    while u:
        x=rq(u); out+=json.load(x); l=x.headers.get('Link') or ''
        u=l.split('<')[1].split('>')[0] if 'rel="next"' in l else None
    return [f for f in out if f['type']=='file' and (f['path'].endswith(('.jsonl','.json')) or f['path']=='README.md')]
def one(a):
    r,f,d=a; p=os.path.join(d,str(abs(hash(f['path']))%10**12)+'_'+os.path.basename(f['path'])[-60:].replace('/','_'))
    if f['path']=='README.md': p=os.path.join(d,'CARD.md')
    try:
        for t in range(12):
            try: b=rq(f"https://huggingface.co/datasets/{r}/resolve/main/{urllib.parse.quote(f['path'])}").read(); break
            except urllib.error.HTTPError as e:
                if e.code!=429: raise
                time.sleep(max(30,min(300,int(e.headers.get('Retry-After') or 60))))
        else: raise Exception('still limited')
        time.sleep(.35)
        open(p,'wb').write(b); return len(b)
    except Exception as e: print('ERR',r,f['path'][:60],e); return 0
for r in open(lst).read().split():
    d=os.path.join(data,r.replace('/','__'))
    if os.path.exists(d): continue
    fs=files(r); s=sum(f['size'] for f in fs)
    if used[0]+s>CAP: print('SKIP cap',r,s); continue
    os.makedirs(d); got=sum(cf.ThreadPoolExecutor(1).map(one,[(r,f,d) for f in fs])); used[0]+=got
    print(r,len(fs),round(got/1e6,1),'total',round(used[0]/1e6),flush=True)

"""python3 -I get2.py LIST DATA CAP_TOTAL_MB : openly licensed datasets, no login; a file over 90 MB only up to its first 90 MB; one thread"""
import json,os,sys,time,urllib.error,urllib.request,urllib.parse,hashlib
lst,data,cap=sys.argv[1:4]; cap=float(cap)*1e6; used=0; PART=90_000_000; PER=130_000_000
def rq(u,h={}):
    for t in range(15):
        try: return urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'curl/8',**h}),timeout=180)
        except urllib.error.HTTPError as e:
            if e.code!=429: raise
            time.sleep(max(30,min(300,int(e.headers.get('Retry-After') or 60))))
        except Exception:
            if t>3: raise
            time.sleep(5)
for r in open(lst).read().split():
    d=os.path.join(data,r.replace('/','__'))
    if os.path.exists(d+'/DONE'): continue
    try: fs=json.load(rq(f"https://huggingface.co/api/datasets/{r}/tree/main?recursive=true&limit=1000"))
    except Exception as e: print('ERR',r,e,flush=True); continue
    fs=[f for f in fs if f['type']=='file' and f['size']>200 and (f['path'].endswith(('.jsonl','.json','.zip')) or f['path']=='README.md')]
    fs.sort(key=lambda f:f['path']!='README.md'); os.makedirs(d,exist_ok=True); got=0
    for f in fs[:260]:
        if used+got>cap or got>PER: break
        p=os.path.join(d,'CARD.md' if f['path']=='README.md' else hashlib.sha1(f['path'].encode()).hexdigest()[:10]+'_'+os.path.basename(f['path'])[-60:])
        try: b=rq(f"https://huggingface.co/datasets/{r}/resolve/main/{urllib.parse.quote(f['path'])}",{'Range':f'bytes=0-{PART-1}'} if f['size']>PART else {}).read(PART)
        except Exception as e: print('ERR',r,f['path'][:50],e); continue
        open(p,'wb').write(b); got+=len(b); time.sleep(.2)
    used+=got; open(d+'/DONE','w').close(); print(r,len(fs),round(got/1e6,1),'total',round(used/1e6),flush=True)

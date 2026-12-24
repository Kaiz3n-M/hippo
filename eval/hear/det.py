import json,sys,subprocess
B,src,lab=sys.argv[1:4]
P=[json.loads(l) for l in open(src)]; L=json.load(open(lab))
inp='\n'.join(json.dumps(p['text'])+'\n'+json.dumps(f'Remember that zzmark{i} is port {i}') for i,p in enumerate(P))+'\n'
r=subprocess.run([B,'extract','--signals'],input=inp,capture_output=True,text=True,env={'HOME':'/nonexistent','HIPPO_HOME':'/nonexistent/h','PATH':'/usr/bin'}).stdout
cur=[];k=0;H=[]
for l in r.split('\n'):
    if 'zzmark' in l.lower(): H.append(cur);cur=[]
    elif '\t' in l: cur.append(l.split('\t',1))
def rp(i,both=True):
    v=L.get(i,{}); q=[{k for k,_ in v.get(j,[])}&{'R','P'} for j in('haiku','sonnet')]
    return all(q) if both else any(q)
def f(i): return bool(L.get(i))
G=lambda h,ks:any(k in ks for k,_ in h)
for name,ks in(('captured',('Global','Project')),('signal',('Signal',)),('heard',('Heard',)),('heard+captured',('Heard','Global','Project'))):
    hit=[(p,h) for p,h in zip(P,H) if G(h,ks)]
    pos=[p for p in P if rp(p['i'])]
    print(f"{name:15} prompts hit {len(hit):4}  R/P by both {sum(rp(p['i']) for p,_ in hit)} by one {sum(rp(p['i'],0) for p,_ in hit)} any label {sum(f(p['i']) for p,_ in hit)} | of {len(pos)} R/P(both) found {sum(1 for p,h in zip(P,H) if rp(p['i']) and G(h,ks))}")
if len(sys.argv)>4:
    for p,h in zip(P,H):
        a=G(h,('Heard',)); 
        if a and not rp(p['i'],0): print('VAIN' if not f(p['i']) else 'FACT',p['dev'],[t[:150] for k,t in h if k=='Heard'])
    for p,h in zip(P,H):
        if rp(p['i'],0) and not G(h,('Heard',)): print('MISS','both' if rp(p['i']) else 'one',p['dev'],[q[1][:160] for q in (L[p['i']].get('sonnet') or L[p['i']]['haiku'])if q[0]!='F'],[x for x in h])

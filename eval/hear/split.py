import json,re,sys
P={}
for l in open('w/test.jsonl'): p=json.loads(l); P[p['i']]=p
L=json.load(open('w/test.lab.json'))
w=lambda t:set(re.findall(r'\w+',t.lower()))
out=[]
for i,p in P.items():
    v=L.get(i)
    if not v: continue
    a=v.get('haiku',[]);b=list(v.get('sonnet',[]))
    for k,q in a:
        m=next((x for x in b if len(w(q)&w(x[1]))/max(1,min(len(w(q)),len(w(x[1]))))>=.6),None)
        if m: b.remove(m); out.append([i,p['dev'],'both' if k==m[0] else 'kind:'+''.join(sorted(k+m[0])),k,max(q,m[1],key=len)])
        else: out.append([i,p['dev'],'one',k,q])
    for k,q in b: out.append([i,p['dev'],'one',k,q])
json.dump(out,open('w/items.json','w'),indent=0)
import collections; print(collections.Counter((x[2],x[3]) for x in out))
for n,x in enumerate(out): 
    if x[2]=='both': print(n,x[1],x[3],x[4][:230].replace('\n',' '))

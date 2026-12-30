import os
import pickle,sys,numpy as np
from collections import Counter
U=os.environ["FIRST_WORK"]
def rank(a,ids,f): o=np.argsort(-f,kind="stable"); return {int(ids[j]):n+1 for n,j in enumerate(o)}
for tag in sys.argv[1:]:
    d=pickle.load(open(f"{U}/f/{tag}.pkl","rb")); N=d["names"]
    for long in (False,True):
        A=[a for a in d["asks"] if a["kind"]=="task" and a["long"]==long]
        if not A: continue
        c=Counter(); reach={}; tot=0; T=len(A); full=Counter(); first=Counter()
        for a in A:
            seen={*a["start"],*a["prompt"]}; ids=a["ids"]; F=a["F"]; ways={n:rank(a,ids,F[:,i]) for i,n in enumerate(N)}
            fu=sum(1/(10+np.argsort(np.argsort(-F[:,i],kind="stable"))) for i in (0,1)); ways["bm+enc"]=rank(a,ids,fu)
            fu=sum(1/(10+np.argsort(np.argsort(-F[:,i],kind="stable"))) for i in (0,1,5,7)); ways["bm+enc+senc+rh"]=rank(a,ids,fu)
            sh={x[0]:x[1] for x in a["short"]}; sr={i:n+1 for n,i in enumerate(sorted(sh,key=lambda i:-sh[i]))}
            ps=[p for p in a["parts"] if p]
            for w,r in ways.items():
                for k in (4,8,20,40):
                    reach[w,k]=reach.get((w,k),0)+sum(any(r[i]<=k for i in p) for p in ps)/len(ps) if ps else reach.get((w,k),0)
                first[w]+= any(r[i]<=4 for p in ps for i in p)
            for p in ps:
                tot+=1
                if set(p)&seen: c["in view"]+=1; continue
                b=min(ways["bm"][i] for i in p); any0=not a["prompt"]
                if long: c[("silent" if any0 else "spoke")+(", note among the 8 read" if b<=8 else ", not among the 8 with most words")+("" if b<=8 else (" (shares none)" if max(F[list(ids).index(i),0] for i in p)<=0 else ""))]+=1
                else:
                    s=max((sh.get(i,-99) for i in p)); rr=min(sr.get(i,999) for i in p)
                    c[("silent" if any0 else "spoke")+(", below the line" if s<-5.6 else ", passes, others better")+(" (not read by the second reader)" if min(ways["bm"][i] for i in p)>0 and all(next((x[2] for x in a["short"] if x[0]==i),None) is None for i in p) else "")]+=1
        print(f"\n== {tag} {'long' if long else 'short'}: {T} tasks, {tot} parts;",dict(c.most_common()))
        n=sum(1 for a in A if any(a["parts"]))
        for w in ways: print(f"   {w:16}",*(f"{k}: {100*reach[w,k]/n:.0f}%" for k in (4,8,20,40)),f" tasks with one among 4: {first[w]}")

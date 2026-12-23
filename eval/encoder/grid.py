"""Held or not, for every question, setting and store: out/grid.<stores>.pkl"""
import pickle
from rr import *
SD={tuple(k.split()):v for k,v in json.load(open(S+"d/sd.json")).items()} if os.path.exists(S+"d/sd.json") else {}
W=[0,.5,1,2,4]
FORMS=[("enc",0)]+[(f,w) for f in("E","U") for w in W]+[("T",w) for w in W[1:]]+[("rrf",w) for w in(.5,1,2)]
def rank(x,form,w,s,sd,k,base,RR):
    if form=="enc": return [x.ids[j] for j in k]
    if form=="rrf":
        r={}
        for i,m in enumerate(base): r[m]=r.get(m,0)+1/(10+i)
        for i,j in enumerate(k): m=x.ids[j]; r[m]=r.get(m,0)+w/(10+i)
        return sorted(r,key=lambda m:-r[m])
    top=x.top[:20 if x.skip else 60]; c=[x.ids[j] for j in k]
    C=top if form=="T" else c if form=="E" else list(dict.fromkeys(top+c))
    z={}
    for m in C:
        kk=x.c.get(m); r=kk["rr"] if kk and kk["rr"] is not None else RR.get((x.q,H[x.text[m]][int(x.asks)]))
        z[m]=r+w*s[x.pos[m]]/sd
    return sorted(z,key=lambda m:-z[m])
def prep(stores):
    X={}
    for s in stores:
        X[s]=[x for n in STORES[s] for x in load(n)]
        for x in X[s]: x.pos={m:i for i,m in enumerate(x.ids)}; x.base=base_order(x)
    return X
if __name__=="__main__":
    st=sys.argv[1:]; O=order(); RR=pickle.load(open(S+"d/rr.pkl","rb")); X=prep(st); G={}
    for s in st:
        G["base",s]=np.array([(held(x,c),tokens(x,u)) for x in X[s] for c,u in [fit(x,x.base)]],np.float32)
    for e in M:
        V=dict(np.load(S+f"vec/{e}.npz"))
        for v in VAR:
            N={s:[near(V,O,x,v,60) for x in X[s]] for s in st}
            sd=float(np.mean([a[b].std() for s in st for a,b in N[s]])) if (e,v) not in SD else SD[e,v]
            for s in st:
                f_=[]
                for x,(a,k) in zip(X[s],N[s]):
                    r=[]
                    for f,w in FORMS: c,u=fit(x,rank(x,f,w,a,sd,k,x.base,RR)); r.append((held(x,c),tokens(x,u)))
                    f_.append(r)
                A=np.array(f_,np.float32)
                for i,(f,w) in enumerate(FORMS): G[(e,v,f,w),s]=A[:,i]
            G["sd",e,v]=sd
        print(e,[max(int(sum(g[j,0] for j,x in enumerate(X[s]) if x.exp)) for c,g in G.items() if c[0][0]==e and c[1]==s) for s in st],flush=True)
    G["meta"]=[(x.group,x.kind,bool(x.exp),x.none) for x in X[st[0]]]
    if not SD: json.dump({f"{k[1]} {k[2]}":v for k,v in G.items() if k[0]=="sd"},open(S+"d/sd.json","w"))
    pickle.dump(G,open(S+"out/grid."+"_".join(st)+".pkl","wb"))

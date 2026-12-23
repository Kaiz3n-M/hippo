"""Second round: keys that favour the distractors, distractors that name nobody, and the key given to today's models only."""
import os,pickle
from rr import *
M["potion"]=("potion","static","","")
ENC=os.environ.get("ENCS","potion gte leafir leafmt minilm gran").split()
OWN={t for n in "AB" for t in [m["text"] for m in json.load(open(S+f"d/{n}.json"))["memories"]]}
K=keys(); CH={json.loads(l)["text"] for l in open(S+"d/chat.jsonl")}
def two(t):
    w=sorted({x.lower() for x in re.findall(r"[A-Za-z][A-Za-z\-]{3,}",t) if x.lower() not in STOP},key=lambda x:(-len(x),x)); return (w+["note","note"])[:2]
def keyed(t,mode,ns):  # mode: r none, inv the owner's name, as hippo's users might, usr the keys the sets use
    if mode=="r": return t
    if t in OWN or mode=="inv" and t not in CH: k=K[t]
    else: a,b=two(t); k="user."+a if ns=="default" else a+"."+b
    return k.replace("."," ").replace("_"," ")+": "+t
class Vec:
    def __init__(s,e):
        s.p=S+f"vec/{e}.more.pkl"; s.e=e; s.d=pickle.load(open(s.p,"rb")) if os.path.exists(s.p) else {}
    def need(s,docs,qs):
        todo=[t for t in dict.fromkeys(docs) if t not in s.d]; tq=[q for q in dict.fromkeys(qs) if "?"+q not in s.d]
        if todo or tq:
            E=Enc(s.e); 
            if todo: s.d.update(zip(todo,E(todo)))
            if tq: s.d.update(zip(["?"+q for q in tq],E(tq,True)))
            pickle.dump(s.d,open(s.p,"wb")); del E
def go(stores,mode,RR,encs=ENC,quiet=False):
    X=[x for n in STORES[stores] for x in load(n)]; A=[x for x in X if x.exp]; near60={}; res={}
    for x in X: x.kt=[keyed(x.text[m],mode,x.ns) for m in x.ids]; x.pos={m:i for i,m in enumerate(x.ids)}; x.base=base_order(x); x.T=x.top[:20 if x.skip else 60]
    sims={}
    for e in encs:
        V=Vec(e); V.need([t for x in X for t in x.kt],[x.q for x in X]); mats={}
        for x in X:
            k=(x.set,x.ns)
            if k not in mats: mats[k]=np.stack([V.d[t] for t in x.kt])
            s=mats[k]@V.d["?"+x.q]; sims[e,id(x)]=(s,np.argsort(-s,kind="stable")[:60])
    # keyed reranker text: the text the reranker reads today, with the key before it
    hk=lambda x,m:x.kt[x.pos[m]][:len(x.kt[x.pos[m]])-len(x.text[m])]+H[x.text[m]][int(x.asks)]
    need=set()
    for x in X:
        c=set(x.T)
        for e in encs: c|={x.ids[j] for j in sims[e,id(x)][1]}
        x.C=c
        for m in c:
            need.add((x.q,hk(x,m)))
            if x.c.get(m,{}).get("rr") is None: need.add((x.q,H[x.text[m]][int(x.asks)]))
    need=[p for p in need if p not in RR]
    if need: RR.update(zip(need,scores(need))); pickle.dump(RR,open(S+"d/rr.pkl","wb"))
    def r0(x,m): k=x.c.get(m); return k["rr"] if k and k["rr"] is not None else RR[x.q,H[x.text[m]][int(x.asks)]]
    r1=lambda x,m:RR[x.q,hk(x,m)]
    P=lambda e,x:sims[e,id(x)]; ids=lambda x,k:[x.ids[j] for j in k]; un=lambda x,e:list(dict.fromkeys(x.T+ids(x,P(e,x)[1])))
    by=lambda c,f:sorted(c,key=lambda m:-f(m))
    F={"today":lambda x:x.base}
    if "potion" in encs:
        F|={"today, key to potion":lambda x:by(x.T,lambda m:r0(x,m)+3*P("potion",x)[0][x.pos[m]]),
        "today, key to reranker":lambda x:by(x.T,lambda m:r1(x,m)+3*x.c[m]["cos"]),
        "today, key to both":lambda x:by(x.T,lambda m:r1(x,m)+3*P("potion",x)[0][x.pos[m]]),
        "key to both, widened":lambda x:by(un(x,"potion"),lambda m:r1(x,m)+3*P("potion",x)[0][x.pos[m]]),
        "key to both, widened, lambda 10":lambda x:by(un(x,"potion"),lambda m:r1(x,m)+10*P("potion",x)[0][x.pos[m]])}
    for e in encs:
        if e=="potion": continue
        sd=SD.get((e,"r" if mode=="r" else "k"))
        F[e+" alone"]=lambda x,e=e:ids(x,P(e,x)[1])
        F[e+" E4"]=lambda x,e=e,sd=sd:by(ids(x,P(e,x)[1]),lambda m:r0(x,m)+4*P(e,x)[0][x.pos[m]]/sd)
        F[e+" E4, key to reranker"]=lambda x,e=e,sd=sd:by(ids(x,P(e,x)[1]),lambda m:r1(x,m)+4*P(e,x)[0][x.pos[m]]/sd)
        F[e+" E2, key to reranker"]=lambda x,e=e,sd=sd:by(ids(x,P(e,x)[1]),lambda m:r1(x,m)+2*P(e,x)[0][x.pos[m]]/sd)
    b=None
    for n,f in F.items():
        h=[];t=[]
        for x in X: c,u=fit(x,f(x)); h.append(held(x,c)); t.append(tokens(x,u))
        h=np.array(h); b=h if b is None else b; ans=np.array([bool(x.exp) for x in X]); t=np.array(t)
        res[n]=(int(h[ans].sum()),int((h&~b)[ans].sum()),int((b&~h)[ans].sum()),round(t[ans].mean()),round(t[~ans].mean()))
        if not quiet: print(f"{stores:9s}{mode:4s} {n:34s} held {res[n][0]} (+{res[n][1]} -{res[n][2]}) tokens {res[n][3]}/{res[n][4]}",flush=True)
    return res
SD={tuple(k.split()):v for k,v in json.load(open(S+"d/sd.json")).items()}
if __name__=="__main__":
    RR=pickle.load(open(S+"d/rr.pkl","rb"))
    for a in sys.argv[1:]: s,m=a.split(":"); go(s,m,RR)

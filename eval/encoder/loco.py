"""LoCoMo: is evidence in the wider reply? The chosen setting, once. Turns have no keys, so the encoder reads the bare turn."""
from more import *
L=os.environ["LOCOMO"]
d=json.load(open(L)); T=list({m["text"]:1 for m in d["memories"]}); HL={t:[t,t] for t in T}
for h in(0,1):
    for l in open(S+f"out/lhint{h}.jsonl"):
        for c in json.loads(l)["cands"]:
            if (c["asked"] is not None)==bool(h): HL[T[int(c["id"][1:])]][h]=c["text"]
print("turns",len(d["memories"]),"different",len(T),"with hints",sum(v[0]!=t for t,v in HL.items()))
by=collections.defaultdict(list)
for m in d["memories"]: by[m["namespace"]].append(m)
D=[json.loads(l) for l in open(S+"out/loco.dump.jsonl")]; C=[json.loads(l) for l in open(S+"out/loco.cands.jsonl")]
X=[]
for i,(q,dd,c) in enumerate(zip(d["queries"],D,C)):
    assert q["q"]==dd["q"]==c["q"]
    x=Q(); x.q=q["q"]; x.kind=q["kind"]; x.exp=q["expected"]; x.ns=q["namespace"]; M_=by[x.ns]; x.ids=[m["id"] for m in M_]; x.text={m["id"]:m["text"] for m in M_}
    x.line={m["id"]:f"#{k+1} {m['text']} (2026-12-22)" for k,m in enumerate(M_)}; x.strict=dd["default"]["reply"]; x.none=x.strict=="no memory"; x.shown=dd["default"]["ids"]; x.c={}
    for k in c["cands"]:
        k["fs"]=k["fs"] if k["fs"] is not None else -math.inf; k["cos"]=k["cos"] if k["cos"] is not None else -math.inf; x.c[k["id"]]=k
    x.asks=any(k["asked"] is not None for k in c["cands"]); x.skip=max(k["fs"] for k in c["cands"])<0.72; x.events=[k["id"] for e in c["events"] for k in c["cands"] if k["eid"]==e]
    x.top=[k["id"] for k in sorted(c["cands"],key=lambda k:-k["fs"]) if math.isfinite(k["fs"])]
    v=sorted((k for k in c["cands"] if k["rr"] is not None),key=lambda k:-(k["rr"]+3*k["fs"])); x.hits=set(x.shown)
    if not x.none: x.hits|={k["id"] for k in [k for j,k in enumerate(v) if j==0 or k["rr"]>=-10.5][:20]}
    x.held_strict=any(e in x.shown for e in x.exp); x.room=350 if x.none else max(0,min(60,1500-tok(x.strict))); x.pos={m:i for i,m in enumerate(x.ids)}; X.append(x)
V=Vec("gte"); V.need(T,[x.q for x in X]); sd=SD["gte","k"]; mats={ns:np.stack([V.d[m["text"]] for m in ms]) for ns,ms in by.items()}; need=set()
for x in X:
    x.s=mats[x.ns]@V.d["?"+x.q]; x.e=[x.ids[j] for j in np.argsort(-x.s,kind="stable")[:60]]
    need|={(x.q,HL[x.text[m]][int(x.asks)]) for m in x.e if x.c.get(m,{}).get("rr") is None}
need=list(need); R1=dict(zip(need,scores(need))); r0=lambda x,m:x.c[m]["rr"] if x.c.get(m,{}).get("rr") is not None else R1[x.q,HL[x.text[m]][int(x.asks)]]
F={"matches only":lambda x:[],"today":base_order,"gte E4 (chosen)":lambda x:sorted(x.e,key=lambda m:-(r0(x,m)+4*x.s[x.pos[m]]/sd)),"gte alone (not decisive)":lambda x:x.e}
A=np.array([bool(x.exp) for x in X]); b=None; sil=np.array([x.none for x in X])
print("answerable",A.sum(),"of them silent",(A&sil).sum())
for n,f in F.items():
    r=[fit(x,f(x)) for x in X]; h=np.array([held(x,c) for x,(c,_) in zip(X,r)]); t=np.array([tokens(x,u) for x,(_,u) in zip(X,r)])
    if n=="today": b=h
    print(n,"held",h[A].sum(),f"{100*h[A].mean():.1f}%","" if b is None else f"+{(h&~b)[A].sum()} -{(b&~h)[A].sum()}","tokens",round(t[A].mean()),round(t[~A].mean()),"silent ones",(h&A&sil).sum())

"""The wider reply of f1e6fed replayed from its candidate dump and its real server's replies."""
import os,json,re,math,pathlib
S=os.environ["WORK"]+"/"
def tok(s): return -(-len(s)//4)
def lines(reply):  # a memory's text may hold newlines
    return [] if reply=="no memory" else re.split(r"\n(?=#\d+ |\[flagged)",reply)
class Q: pass
def load(n):
    d=json.load(open(S+f"d/{n}.json")); R=json.load(open(S+f"out/{n}.full.json"))["replies"]; T=json.load(open(S+f"out/{n}.strict.json"))["replies"]
    C=[json.loads(l) for l in open(S+f"out/{n}.cands.jsonl")]
    byns={}
    for ns in {q["namespace"] for q in d["queries"]}:
        byns[ns]=[m for m in d["memories"] if m["id"].startswith("fill") or m["namespace"]==ns]
    out=[]
    for i,(q,r,t,c) in enumerate(zip(d["queries"],R,T,C)):
        x=Q(); x.i=i; x.set=n[0]; x.q=q["q"]; x.kind=q["kind"]; x.exp=q["expected"]; x.ns=q["namespace"]; x.mem=byns[x.ns]
        x.group=(n[0],sorted(x.exp)[0]) if x.exp else (n[0],f"q{i}")
        x.full=r; x.strict=t; x.none=t=="no memory"
        x.ids=[m["id"] for m in x.mem]; x.text={m["id"]:m["text"] for m in x.mem}
        num={m["id"]:k+1 for k,m in enumerate(x.mem)}
        x.line={m["id"]:f"#{num[m['id']]} "+(f"[{m['key']}] " if m.get("key") else "")+m["text"]+" (2026-12-22)" for m in x.mem}
        x.key={m["id"]:m.get("key") for m in x.mem}
        x.c={}
        for k in c["cands"]:
            k["id"]=k["id"].split("@")[0]; k["fs"]=k["fs"] if k["fs"] is not None else -math.inf; k["cos"]=k["cos"] if k["cos"] is not None else -math.inf
            x.c[k["id"]]=k
        x.asks=any(k["asked"] is not None for k in c["cands"])
        x.skip=max(k["fs"] for k in c["cands"])<0.72
        x.events=[k["id"] for e in c["events"] for k in c["cands"] if k["eid"]==e]
        order=sorted(c["cands"],key=lambda k:-k["fs"])
        x.top=[k["id"] for k in order if math.isfinite(k["fs"])]
        x.shown=[m for m in x.ids if x.text[m] in t] if not x.none else []
        x.hits=set(x.shown)
        if not x.none:
            v=sorted((k for k in c["cands"] if k["rr"] is not None),key=lambda k:-(k["rr"]+3*k["fs"]))
            x.hits|={k["id"] for j,k in enumerate(v) if j==0 or k["rr"]>=-10.5 or k["id"] in x.events and False}
            x.hits=set(x.shown)|{k["id"] for k in [k for j,k in enumerate(v) if j==0 or k["rr"]>=-10.5][:20]}
        x.held_strict=any(x.text[e] in t for e in x.exp)
        x.room=350 if x.none else min(60,1500-tok(t))
        out.append(x)
    return out
def base_order(x):
    n=20 if x.skip else 60; s={}
    for m in x.top[:n]:
        k=x.c[m]
        if k["rr"] is not None: s[m]=k["rr"]+3*k["cos"]
    if s:
        t=max(x.c[m]["rr"]+3*x.c[m]["fs"] for m in s)
        for j,e in enumerate(x.events):
            k=x.c[e]
            if e in s: s[e]=max(k["rr"]+3*k["fs"],t-.01*(j+1))+3*(k["cos"]-k["fs"])
    return sorted(s,key=lambda m:-s[m])
def fit(x,order):
    out=[];used=0
    for m in order:
        if m in x.hits: continue
        c=tok(x.line[m])+1
        if used+c<=x.room or (x.none and not out): used+=c; out.append(m)
        elif x.room-used<8: break
    return out,used
def held(x,close): return x.held_strict or any(e in close for e in x.exp)
def tokens(x,used): return (0 if x.none else len(x.strict)/4)+used
STORES={"small":["A","B"],"1000":["A1000","B1000"],"5000":["A5000","B5000"],"other":["Aother","Bother"],"chat1000":["Achat1000","Bchat1000"],"chat5000":["Achat5000","Bchat5000"]}
if __name__=="__main__":
    import sys
    for s in sys.argv[1:] or STORES:
        for n in STORES[s]:
            X=load(n); real=same=rep=0; tk=[0,0]; diff=[]
            for x in X:
                c,u=fit(x,base_order(x)); rc=[m for m in x.ids if m not in x.shown and x.text[m] in x.full]
                assert x.none or x.full.startswith(x.strict)
                if x.exp: real+=any(x.text[e] in x.full for e in x.exp); rep+=held(x,c)
                same+=set(c)==set(rc); tk[0]+=len(x.full)/4; tk[1]+=tokens(x,u)
                if set(c)!=set(rc) and len(diff)<3: diff.append((x.q,x.none,x.room,len(c),len(rc),[x.line[m] for m in set(c)^set(rc)][:3]))
            print(n,"held real",real,"replay",rep,"same close set",same,"/",len(X),"tokens %.0f %.0f"%(tk[0]/len(X),tk[1]/len(X)),*diff,sep="  ")

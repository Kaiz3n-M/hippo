import os
import sys; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from sel import *
from collections import defaultdict
def cand(a): # what is learned from: the 60 nearest by the encoders and the 30 with most words
    F=a["F"]; return np.array(sorted({*np.argsort(-F[:,1])[:60],*np.argsort(-F[:,0])[:30]}))
def prep(A,use):
    cols=[FN.index(u) for u in use]
    for a in A:
        if "X" not in a: a["X"]=feats(a)
        a["c"]=cand(a); a["Xc"]=a["X"][a["c"]][:,cols]; nd={i for p in a["parts"] for i in p}; own=set(a["own"])
        a["y"]=np.array([1.0 if int(i) in nd else 0.7 if int(i) in own else 0.0 for i in a["ids"][a["c"]]])
def train(A,l2=3.0):
    X=np.concatenate([a["Xc"] for a in A]); y=np.concatenate([a["y"] for a in A]); w=np.concatenate([np.full(len(a["c"]),a.get("w",1.0)) for a in A]); return fit(X,y,w,l2)
def choose(a,s,line,k,first=None,room=1500):
    """s: scores of a["c"]. The best speaks only over `first`; then all over `line`, k at most."""
    o=np.argsort(-s); r=[]
    if s[o[0]]<(first if first is not None else line): return r
    for j in o[:k]:
        i=int(a["ids"][a["c"][j]])
        if s[j]<line: break
        if a["len"][i]+40>room or i in a["start"]: continue
        room-=a["len"][i]+40; r.append(i)
    return r
def tally(A,shown):
    t=defaultdict(float)
    for a in A:
        r=shown(a); k=a["kind"]; t[k]+=1; t[k+" spoke"]+=bool(r); t[k+" notes"]+=len(r); t[k+" chars"]+=sum(a["len"].get(i,0) for i in r)
        if k=="task":
            v=view(a,r)
            if v is not None: t["n"]+=1; t["view"]+=v; t["full"]+=v==1; t["belong"]+=len(set(r)&set(a["own"])); t["l%d n"%a["long"]]+=1; t["l%d view"%a["long"]]+=v
    return t
def line(t): 
    f=lambda a,b: 100*t[a]/max(t[b],1)
    return f"view {f('view','n'):.1f}% (short {f('l0 view','l0 n'):.1f} long {f('l1 view','l1 n'):.1f}) full {t['full']:.0f}/{t['n']:.0f} notes/task {t['task notes']/max(t['task'],1):.1f} belong {100*t['belong']/max(t['task notes'],1):.0f}% chars {t['task chars']/max(t['task'],1):.0f} | open: spoke {t['open spoke']:.0f}/{t['open']:.0f} notes {t['open notes']:.0f} | ordinary {t['ordinary spoke']:.0f}/{t['ordinary']:.0f} notes {t['ordinary notes']:.0f}"
def crossed(A,use,l2=3.0):
    """Scores of each message by a fit on the other projects."""
    prep(A,use); S={}
    for g in sorted({a["project"] for a in A}):
        M=train([a for a in A if a["project"]!=g],l2)
        for a in A:
            if a["project"]==g: S[id(a)]=pred(M,a["Xc"])
    return S
def lines(A,S,k,gap,budget=1.0):
    """The lowest line with no more notes at `open` and at `ordinary` than today, on A."""
    t=tally(A,lambda a:a["prompt"]); best=None
    for x in np.arange(-6,2,.1):
        u=tally([a for a in A if a["kind"]!="task"],lambda a:choose(a,S[id(a)],x-gap,k,x))
        if u["open notes"]<=budget*t["open notes"] and u["ordinary notes"]<=budget*t["ordinary notes"]: return x
    return 2
def held(A,use,k,gap,l2=3.0,ev=None,budget=1.0):
    S=crossed(A,use,l2); L={}
    for g in {a["project"] for a in A}: L[g]=lines([a for a in A if a["project"]!=g],S,k,gap,budget)
    return S,L
if __name__=="__main__":
    sets=sys.argv[1:]; A=load(sets); print(len(A),sorted({a["project"] for a in A}))
    prep(A,FN)
    def rep(name,sh):
        for s in sorted({a["set"].split("-")[0].rstrip("2")+"-"+a["set"].split("-")[-1] for a in A}):
            B=[a for a in A if a["set"].split("-")[0].rstrip("2")+"-"+a["set"].split("-")[-1]==s]; print(f"{name:38} {s:15}",line(tally(B,sh)))
    rep("today",lambda a:a["prompt"])
    for nm,use in (("enc only",["enc-fl","enc","best-fl","best","long","mlen","size"]),("enc + words",["enc-fl","enc","bm-ub","bm","rk_enc","rk_bm","long","mlen","size","best-fl","best","enc*l","bm*l"]),("+ conversation",["enc-fl","enc","bm-ub","bm","rk_enc","rk_bm","long","mlen","size","best-fl","best","enc*l","bm*l","sup","cnt","len"]),("own enc + words + reader",["own-fl","own","bm-ub","bm","l6","rh","rp","rk_bm","long","mlen","size","rh*l","bm*l","len"]),("everything",FN)):
        for k,gap in ((4,0.0),(6,1.0),(8,1.5)):
            S,L=held(A,use,k,gap); rep(f"{nm} k{k} gap{gap} line~{np.mean(list(L.values())):.1f}",lambda a:choose(a,S[id(a)],L[a["project"]]-gap,k,L[a["project"]]))

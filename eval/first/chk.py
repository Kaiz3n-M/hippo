from cv import *
import copy
def only(A,keep):
    """The same messages in a store that holds only what `keep` lets through."""
    B=[]
    for a in A:
        m=np.array([keep(a,int(i)) for i in a["ids"]]); 
        if m.sum()<5: continue
        b={k:v for k,v in a.items() if k not in("X","c","Xc","y")}; b["ids"],b["F"],b["S"]=a["ids"][m],a["F"][m],a["S"][m]; s=set(map(int,b["ids"])); b["prompt"]=[i for i in a["prompt"] if i in s]
        B.append(b)
    return B
def fake(A):
    """Notes without a conversation get one of eight neighbours, so that having one says nothing."""
    done={}
    for a in A:
        k=a["set"]
        if k not in done:
            pos=dict(a["pos"]); by={s:list(v) for s,v in a["by"].items()}; l=[i for i in sorted(a["len"]) if i not in pos]
            for n,i in enumerate(l): s=f"x{n//8}"; by.setdefault(s,[]).append(i); pos[i]=(s,n%8)
            done[k]=(pos,by)
        a["pos"],a["by"]=done[k]
    return A
USE=["enc-fl","enc","bm-ub","bm","rk_enc","rk_bm","long","mlen","size","best-fl","best","enc*l","bm*l","sup","cnt","len"]
if __name__=="__main__":
    A=fake(load(["blind-small","blind-large","together-small","together2-small","together-large","together2-large"])); prep(A,USE); K="blind together"
    def rep(name,B,sh):
        for s in sorted({a["set"].replace("2","") for a in B}): C=[a for a in B if a["set"].replace("2","")==s]; print(f"{name:30} {s:15}",line(tally(C,sh)))
    rep("today",A,lambda a:a["prompt"])
    for k,gap in ((4,0),(4,1.0),(6,1.0),(8,1.5)):
        S,L=held(A,USE,k,gap); rep(f"new k{k} gap{gap} line {np.mean(list(L.values())):.1f}",A,lambda a:choose(a,S[id(a)],L[a["project"]]-gap,k,L[a["project"]]))
    # one project alone in the store
    P=[]
    for a in A:
        if "small" not in a["set"]: continue
        P.append(a)
    own={}
    for a in P:
        for i in a["own"]:
            if i in a["pos"]: own.setdefault((a["set"],a["project"]),set()).add(a["pos"][i][0])
    B=only(P,lambda a,i:i in a["pos"] and a["pos"][i][0] in own.get((a["set"],a["project"]),()))
    prep(B,USE); print("one project alone, notes in the store:",np.median([len(b["ids"]) for b in B]))
    rep("today (as in the mixed store)",B,lambda a:a["prompt"])
    for k,gap in ((4,0),(6,1.0),(8,1.5)):
        S,L=held(A,USE,k,gap); T={}
        for g in {b["project"] for b in B}: T[g]=train([a for a in A if a["project"]!=g])
        s={id(b):pred(T[b["project"]],b["Xc"]) for b in B}; rep(f"new k{k} gap{gap}",B,lambda a:choose(a,s[id(a)],L[a["project"]]-gap,k,L[a["project"]]))

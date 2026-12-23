import os,pickle,sys,json,numpy as np
S=os.environ["WORK"]+"/"
G=pickle.load(open(S+"out/grid.small_1000_5000_other.pkl","rb")); meta=G["meta"]; A=np.array([m[2] for m in meta]); ST=["small","1000","5000"]
CF=sorted({c[0] for c in G if isinstance(c[0],tuple)},key=str)
base={s:G["base",s][A,0] for s in ST+["other"]}; tb={s:(G["base",s][A,1].mean(),G["base",s][~A,1].mean()) for s in ST}
H={s:np.array([G[c,s][A,0] for c in CF]) for s in ST+["other"]}
print("base",{s:int(v.sum()) for s,v in base.items()},{s:tuple(map(round,v)) for s,v in tb.items()})
g=[m[0] for m in meta if m[2]]; ug=sorted(set(g)); gi=np.array([ug.index(x) for x in g]); print(len(ug),"groups")
def cv(sel,reps=20,show=False):
    """mean over divisions of held out-of-fold; sel: indices of settings allowed"""
    sel=np.array(sel); tot=sum(H[s][sel] for s in ST); out={s:[] for s in H}; gl={s:[] for s in H}; pick={}
    for r in range(reps):
        f=np.random.RandomState(r).permutation(len(ug))%5; f=f[gi]; got={s:np.zeros(len(g)) for s in H}
        for k in range(5):
            b=sel[np.argmax(tot[:,f!=k].sum(1))]; pick[CF[b]]=pick.get(CF[b],0)+1
            for s in H: got[s][f==k]=H[s][b][f==k]
        for s in H: out[s].append(got[s].sum()-base[s].sum()); gl[s].append(((got[s]>base[s]).sum(),(got[s]<base[s]).sum()))
    r={s:(round(float(np.mean(out[s])),1),tuple(np.round(np.mean(gl[s],0),1).tolist())) for s in H}
    if show: print("   picked",sorted(pick.items(),key=lambda x:-x[1])[:6])
    return r
if __name__=="__main__":
    small=["minilm","leafir","leafmt","arcxs","gran","granr2","gte","blink","winz"]
    ix=lambda f:[i for i,c in enumerate(CF) if f(c)]
    for name,f in {"all 12":lambda c:True,"at most 100 MB":lambda c:c[0] in small,"<=100MB, BERT shape":lambda c:c[0] in ["minilm","leafir","leafmt","arcxs","gte"],"<=100, no keys/hints":lambda c:c[0] in small and c[1]=="r",
        "encoder alone (no rerank)":lambda c:c[0] in small and c[2]=="enc","today's candidates only":lambda c:c[0] in small and c[2]=="T","rrf":lambda c:c[0] in small and c[2]=="rrf","union":lambda c:c[0] in small and c[2]=="U","replace":lambda c:c[0] in small and c[2]=="E","reranker alone over union":lambda c:c[0] in small and c[2]=="U" and c[3]==0}.items(): print(name,cv(ix(f),show=True))
    for e in dict.fromkeys(c[0] for c in CF): print(e,cv(ix(lambda c:c[0]==e),show=True))
    print("\ntable, raw text / key+hints: held small,1000,5000,other")
    for e in dict.fromkeys(c[0] for c in CF):
        for v in("r","k","h","kh"):
            print(e,v," ".join(f"{f}{w}:"+"/".join(str(int(H[s][CF.index((e,v,f,w))].sum())) for s in H) for f,w in [("enc",0),("T",2),("T",4),("E",0),("E",2),("E",4),("U",2),("U",4),("rrf",.5),("rrf",1),("rrf",2)]))
    print("\nno extra reranking",cv(ix(lambda c:c[0] in small and c[2] in("enc","T","rrf")),show=True)); print("encoder alone, raw text",cv(ix(lambda c:c[0] in small and c[2]=="enc" and c[1]=="r"),show=True))
    print("encoder alone, unanswerable and answerable tokens:",[(s,G["base",s][A,1].mean().round(1),G[("gte","k","enc",0),s][A,1].mean().round(1),G["base",s][~A,1].mean().round(1),G[("gte","k","enc",0),s][~A,1].mean().round(1)) for s in ST])
    c=G[("gte","k","enc",0),"5000"]; print([max(abs(G[("gte","k",f,w),s][m,1].mean()/G["base",s][m,1].mean()-1) for f,w in [("enc",0),("E",4),("rrf",2)] for m in(A,~A)) for s in ST])

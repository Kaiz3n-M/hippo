"""Where the first note of a decision is lost, and the choice tried for it (src/first.rs, HIPPO_FIRST=1).

FIRST_WORK: a folder for stores and results, with hippo-feat (this commit's parent with dump.patch) and
hippo-first (this build). FIRST_KEEP: a folder with models/ and the material of eval/find, together, unseen, ending in /.

  feat.py blind | together | sde | find   every note's figures for every message
  cause.py blind-small blind-large        where the needed notes fall out, and what each order would reach
  cv.py SET...                            rules fitted and lines drawn with the message's project left out
  tune.py                                 the settings compared, the same way
  fnd.py                                  the rule on eval/find, which had no part in it
  real.py SET..., then realt.py           the build itself beside today's and the simulation
  tim.py                                  time at 650, 1,650 and 10,000 notes

All material here is development material: nothing it says is a result.
"""
import os
import pickle,sys,glob,numpy as np
U=os.environ["FIRST_WORK"]
np.random.seed(0)
def load(tags):
    A=[]
    for t in tags:
        for f in sorted(glob.glob(f"{U}/f/{t}.pkl")):
            if f.endswith(".real.pkl"): continue
            d=pickle.load(open(f,"rb")); size=t.split("-")[-1] if "small" in f or "large" in f else "own"
            pos={}
            by={}
            for i in sorted(d["org"]): by.setdefault(d["org"][i],[]).append(i)
            for s,v in by.items():
                for n,i in enumerate(v): pos[i]=(s,n)
            for a in d["asks"]:
                ok=np.array([int(i) in d["mem"] for i in a["ids"]]); a["ids"],a["F"],a["S"]=a["ids"][ok],a["F"][ok],a["S"][ok]; a["prompt"]=[i for i in a["prompt"] if i in d["mem"]]
                a["set"]=d["tag"]; a["pos"]=pos; a["by"]=by; a["len"]={i:len(x[0]) for i,x in d["mem"].items()}; a["project"]=("find:" if f.split("/")[-1].startswith("find") else "sde:" if a["group"]=="sde" else "")+a["group"]; A.append(a)
    return A
def feats(a):
    F=a["F"]; ids=a["ids"]; n=len(ids); bm,enc,own,l6,sbm,senc,senc2,sl6,rh,rp,rs=F.T
    nw=max(1,len({w.lower() for w in a["text"].split()})); r=np.sqrt(nw)
    o=np.sort(enc)[::-1]; fl=o[5:25].mean() if n>10 else o.mean(); oo=np.sort(own)[::-1]; flo=oo[5:25].mean() if n>10 else oo.mean()
    b=np.sort(bm)[::-1]; ub=b[3:10].mean() if n>10 else 0
    rk=lambda f: np.log1p(np.argsort(np.argsort(-f,kind="stable"),kind="stable"))
    idx={int(i):k for k,i in enumerate(ids)}
    # the best and the mean of what was said close by in the same conversation
    sup=np.full(n,0.0); cnt=np.zeros(n); top=set(np.argsort(-enc)[:15])
    for k,i in enumerate(ids):
        p=a["pos"].get(int(i))
        if p:
            v=a["by"][p[0]]; nb=[idx[j] for j in v[max(0,p[1]-3):p[1]+4] if j!=i and j in idx]
            if nb: sup[k]=np.sort(enc[nb])[::-1][:2].mean()-fl; cnt[k]=sum(x in top for x in nb)
    L=np.array([a["len"][int(i)] for i in ids])/200
    lng=float(a["long"]); X=np.stack([enc-fl,own-flo,enc,own,l6,(bm-ub)/r,bm/r,senc-fl,rh,rp,rs,rk(enc),rk(bm),sup,np.log1p(cnt),L,np.full(n,lng),np.full(n,np.log(n)),np.full(n,np.log(len(a["text"]))),(enc-fl)*lng,rh*lng,(bm-ub)/r*lng,np.full(n,o[0]-fl),np.full(n,o[0])],1)
    return X
FN="enc-fl own-fl enc own l6 bm-ub bm senc-fl rh rp rs rk_enc rk_bm sup cnt len long size mlen enc*l rh*l bm*l best-fl best".split()
def fit(X,y,w,l2=1.0,it=30):
    m,s=X.mean(0),X.std(0)+1e-6; Z=np.c_[(X-m)/s,np.ones(len(X))]; b=np.zeros(Z.shape[1]); R=np.eye(len(b))*l2; R[-1,-1]=0
    for _ in range(it):
        p=1/(1+np.exp(-np.clip(Z@b,-30,30))); g=Z.T@(w*(p-y))+R@b; H=(Z*(w*p*(1-p))[:,None]).T@Z+R; d=np.linalg.solve(H,g); b-=d
        if abs(d).max()<1e-5: break
    return m,s,b
def pred(M,X): m,s,b=M; return ((X-m)/s)@b[:-1]+b[-1]
def view(a,ids):
    ps=[p for p in a["parts"] if p]; s={*a["start"],*ids}; return sum(bool(set(p)&s) for p in ps)/len(ps) if ps else None

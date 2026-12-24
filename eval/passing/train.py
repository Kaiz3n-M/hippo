"""python3 train.py MODEL_DIR MESSAGES.json OUT : fits the clause classifier of src/passing.rs and prints a cross-validation."""
import json,sys,numpy as np
from clf import *
M=json.load(open(sys.argv[2])); C=[clauses(m["message"]) for m in M]
Y=[np.array([label(c,m["lasting"]) for c in cs]) for cs,m in zip(C,M)]; F=[X(c) for c in C]
S=[None]*len(M)
for k in range(4):
    w=fit(np.vstack([F[i] for i in range(len(M)) if M[i]["b"]%4!=k]),np.concatenate([Y[i] for i in range(len(M)) if M[i]["b"]%4!=k]),5)
    for i in range(len(M)):
        if M[i]["b"]%4==k:S[i]=F[i]@w
for th in (-.6,-.4,-.2,0,.2,.4):
    print(th,"lasting heard %.2f"%np.mean([(s[y==1]>th).any() for s,y,m in zip(S,Y,M) if m["lasting"]]),"others flagged %.2f"%np.mean([s.max()>th for s,m in zip(S,M) if not m["lasting"]]))
w=fit(np.vstack(F),np.concatenate(Y),5)
open(sys.argv[3],"w").write("\n".join(" ".join("%d"%round(v*1000) for v in w[i:i+24]) for i in range(0,len(w),24))+"\n")
json.dump([[c,float(z)] for c,z in zip(sum(C[:40],[]),np.vstack(F[:40])@w)],open("parity.json","w"))

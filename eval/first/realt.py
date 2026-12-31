from chk import *
import os
A=load(["blind-small","blind-large","together-small","together2-small","together-large","together2-large","sde-*","find-*"]); R={}
use=["enc","sup","cnt","bm-ub","size"]
F=fake(load(["blind-small","blind-large","together-small","together2-small","together-large","together2-large"])); prep(F,use); M=train(F); prep(A,use)
same=n=0; B=[]
for a in A:
    p=f"{U}/f/{a['set']}.real.real.pkl"
    if not os.path.exists(p): continue
    if p not in R: R[p]=pickle.load(open(p,"rb"))
    r=[i for i in R[p][a["id"]][0] if i in a["len"]]; a["real"]=r; o=f"{U}/f/{a['set']}.real.pkl"; a["trial"]=[i for i in (R.setdefault(o,pickle.load(open(o,"rb"))) if o not in R else R[o])[a["id"]][0] if i in a["len"]] if os.path.exists(o) else []; s=choose(a,pred(M,a["Xc"]),-3.0,8,-1.5,room=1500) or a["prompt"][:1]; a["sim"]=s; same+=set(s)==set(r); n+=1; B.append(a)
print("the same notes as the trial at",sum(set(a["trial"])==set(a["real"]) for a in B)); print("build and simulation say the same at",same,"of",n)
nm=lambda a:"find" if a["set"][:4]=="find" else "sde" if a["set"][:3]=="sde" else a["set"].replace("2","")
for s in dict.fromkeys(map(nm,B)):
    C=[a for a in B if nm(a)==s]
    for t,k in (("today","prompt"),("simulated","sim"),("trial","trial"),("BUILD","real")): print(f"{s:16}{t:10}",line(tally(C,lambda a:a[k])))

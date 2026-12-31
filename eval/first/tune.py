from chk import *
use=["enc","sup","cnt","bm-ub","size"]; T=["blind-small","blind-large","together-small","together2-small","together-large","together2-large"]
F=fake(load(T)); prep(F,use); D=load(T+["sde-*"]); prep(D,use)
from collections import Counter
nm=lambda a:"sde" if a["set"][:3]=="sde" else a["set"].replace("2","")
for a in D: o=np.argsort(-a["F"][:,1])[:15]; a["known"]=sum(int(i) in a["pos"] for i in a["ids"][o])
P={a["project"] for a in D}; MM={g:train([a for a in F if a["project"]!=g]) for g in P}
for a in D: a["s"]=pred(MM[a["project"]],a["Xc"])
print("known among 15:",{s:sorted(Counter(a["known"] for a in D if nm(a)==s).items()) for s in ("blind-large","together-large")})
def rep(name,sh):
    r=[]
    for s in ("blind-small","blind-large","together-small","together-large","sde"):
        t=tally([a for a in D if nm(a)==s],sh); r.append(f"{100*t['view']/t['n']:.0f}% ({t['task notes']/t['task']:.1f}n {t['task chars']/t['task']:.0f}c; open {t['open spoke']:.0f}/{t['open notes']:.0f}, ord {t['ordinary spoke']:.0f}/{t['ordinary notes']:.0f})")
    print(f"{name:34}"," | ".join(r),flush=True)
rep("today",lambda a:a["prompt"])
for k,gap,room,bud in ((6,1.0,1200,.5),(6,1.0,1500,.5),(8,1.5,1200,.5),(8,1.5,1500,.5),(8,1.5,1500,.4),(8,2.0,1500,.4)):
    S=crossed(F,use); L={g:lines([a for a in F if a["project"]!=g],S,k,gap,bud) for g in P}
    for need in (8,5,3,1):
        rep(f"k{k} gap{gap} room{room} b{bud} known>={need}",lambda a:a["prompt"] if a["known"]<need else choose(a,a["s"],L[a["project"]]-gap,k,L[a["project"]],room=room) or a["prompt"][:1])

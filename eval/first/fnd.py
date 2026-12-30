"""The rule on material it was not chosen on (eval/find): without conversations, and as if each place were one."""
import os
from chk import *
A=fake(load(["blind-small","blind-large","together-small","together2-small","together-large","together2-large"])); use=["enc","sup","cnt","bm-ub","size"]
B=load(["find-*"]); print(len(B),sorted({a["project"] for a in B}),"notes",[len(a["ids"]) for a in B][::144])
from collections import Counter
print(Counter((a["kind"],a["id"].split("-")[-1]) for a in B))
S,L=held(A,use,8,1.5,budget=.4); x=lines(A,S,8,1.5,.4); prep(A,use); M=train(A)
def show(B,tag):
    prep(B,use); s={id(b):pred(M,b["Xc"]) for b in B}; n=lambda a:choose(a,s[id(a)],x-1.5,8,x,room=1500)
    for nm,f in (("today",lambda a:a["prompt"]),("new",n),("new, else today's first",lambda a:n(a) or a["prompt"][:1]),("new, else today's",lambda a:n(a) or a["prompt"])): print(f"{tag} {nm}".ljust(40),line(tally(B,f)))
show(B,"own store, no conversations")
B2=fake(load(["find-*"])); show(B2,"filler conversations of 8")
C=load(["find-*"])
import json
case={}
for n in json.load(open(os.environ["FIRST_KEEP"]+"find/dev/short.json")): case[" ".join(n["text"].split())]=n["case"]
for a in C:
    # as if each place's notes came from one conversation
    if "done" in a: continue
import pickle
for a in C:
    d=pickle.load(open(f"{U}/f/{a['set']}.pkl","rb")) if not hasattr(fake,a["set"]) else getattr(fake,a["set"]); setattr(fake,a["set"],d)
    if not hasattr(fake,a["set"]+"p"):
        by={}; pos={}
        for i in sorted(d["mem"]): by.setdefault(case.get(" ".join(d["mem"][i][0].split()),"?"),[]).append(i)
        for s,v in by.items():
            for k,i in enumerate(v): pos[i]=(s,k)
        setattr(fake,a["set"]+"p",(pos,by))
    a["pos"],a["by"]=getattr(fake,a["set"]+"p")
show(C,"one conversation a place")

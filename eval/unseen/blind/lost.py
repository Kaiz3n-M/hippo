"""Beside the result, written after the run: where the parts that were never shown were lost.   lost.py MATERIAL WORK      settings as for run.py"""
import sys
from collections import Counter
sys.argv.insert(1,"report"); sys.dont_write_bytecode=True
import run as R
k=R.marks(); rows=R.load(R.W,"run.json"); org={i:s for i,_,s in R.mems(R.W+"/small.db") if s}; sess=R.load(R.W,"read.json"); by={}
for i in sorted(org): by.setdefault(org[i],[]).append(i)
for t in ("touchline/c2a","touchline/c6a","kerbside/c1a","kerbside/c2a"):
    for x in rows:
        if x["id"]==t and x["is"]=="task":
            sh={i for s in x["said"] for i in R.ids(s)}; to=set(R.ids(x["told"][0])); print(t,x["store"],[(p,bool(set(p)&sh),bool(set(p)&(sh|to))) for p in k[t]["parts"]])
for st in R.STORES:
    c=Counter(); T=Counter(); right=Counter()
    for x in rows:
        if x["store"]!=st or x["is"]!="task": continue
        s=sess[x["id"][:-1]]; pr=R.ids(x["said"][1]); sh={i for q in x["said"] for i in R.ids(q)}; to=set(R.ids(x["told"][0])); n=sum(org.get(i)==s for i in pr)
        T["tasks"]+=1; T[f"right conversation, {min(n,2)}{'+' if n>1 else ''} notes with the prompt"]+=1; T["nothing shown with prompt"]+=not pr
        cnt=Counter(org.get(i) for i in pr if i in org); 
        if to: right["told from the right conversation" if org[next(iter(to))]==s else "told from another"]+=1
        for p in map(set,k[x["id"]]["parts"]):
            if not p or p&sh: continue
            ids=by[s]; at=[ids.index(i) for i in sh if org.get(i)==s]
            near=any(abs(ids.index(i)-a)<=3 for i in p for a in at)
            c["won" if p&to else "fewer than two notes of the right conversation shown" if n<2 else "two shown, another conversation had as many or more" if to and org[next(iter(to))]!=s else "right conversation, too far away in it" if not near else "right conversation, near, not told"]+=1
    print(st,dict(T),dict(right)); print("   parts a note holds and that were not shown:",sum(c.values()),dict(c))

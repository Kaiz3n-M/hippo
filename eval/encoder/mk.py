"""The stores as `hippo bench` reads them (each project's copy of the distractors), A and B as each other's distractors,
and every text as a question about itself, which makes the bench print the text with the hints the reranker reads."""
import json,os,sys
S=os.environ["WORK"]+"/"; J=lambda f:json.load(open(S+"d/"+f,encoding="utf-8")); W=lambda d,f:json.dump(d,open(S+"d/"+f,"w",encoding="utf-8"),ensure_ascii=False)
if sys.argv[1:]==["hints"]:
    T={m["id"]:m["text"] for m in J("hint0.json")["memories"]}; H={t:[t,t] for t in T.values()}
    for h in(0,1):
        for l in open(S+f"out/hint{h}.jsonl"):
            for c in json.loads(l)["cands"]:
                if (c["asked"] is not None)==bool(h): H[T[c["id"]]][h]=c["text"]
    W(H,"hints.json"); sys.exit()
def hints(T,p):
    mem=[{"id":f"t{i}","text":t,"namespace":"p"} for i,t in enumerate(T)]
    for h,a in((0,""),(1,"what is the name of ")):
        W({"name":"hint","memories":mem,"queries":[{"id":f"t{i}","q":a+t[:300].replace("?","" if a else "?"),"namespace":"p","expected":[f"t{i}"],"kind":"plain"} for i,t in enumerate(T)]},f"{p}{h}.json")
a,b=J("A.json"),J("B.json")
for n,x,y in(("A",a,b),("B",b,a)): W({**x,"memories":[{"id":f"fill{i}","text":m["text"],"key":m.get("key")} for i,m in enumerate(y["memories"])]+x["memories"]},n+"other.json")
T={}
for n in "A B Aother Bother A1000 B1000 A5000 B5000 Achat1000 Bchat1000 Achat5000 Bchat5000".split():
    d=J(n+".json"); ns=sorted({q["namespace"] for q in d["queries"]}); M=[]
    for m in d["memories"]:
        T[m["text"]]=1; M+=[{**m,"id":f"{m['id']}@{x}","namespace":x} for x in ns] if m["id"].startswith("fill") else [m]
    W({**d,"memories":M},n+".bench.json")
hints(list(T),"hint"); hints(list({m["text"]:1 for m in json.load(open(os.environ["LOCOMO"]))["memories"]}),"lhint")

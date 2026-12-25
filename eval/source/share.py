"""python3 share.py ROOT... : every `remember` of recorded sessions, with what the user had said and what tools had shown by then."""
import glob,json,os,re,sys,collections
STOP=set("the a an and or of to in on for is are was were be been it its this that these those with as at by from not no so when then than if user users project uses use used into out only must should can will has have had do does did also per via which who what where why how all any each they them their he she his her i we you my our your because since after before over under about but there here more most one two new still just like need needs wants want prefer prefers developer".split())
def norm(w):
    w=w.lower().strip("._-/:'\"`")
    for s in ("ing","ed","es","s"):
        if len(w)>len(s)+3 and w.endswith(s) and w.isalpha(): return w[:-len(s)]
    return w
TOK=re.compile(r"[A-Za-z0-9][A-Za-z0-9._/:@+-]*")
def words(t): return {norm(x) for x in TOK.findall(t)}|{norm(y) for x in TOK.findall(t) for y in re.split(r"[._/:@+-]",x) if y}
def content(t): return [n for n in dict.fromkeys(norm(x) for x in TOK.findall(t)) if n and n not in STOP and (len(n)>2 or n.isdigit())]
def spec(w): return bool(re.search(r"\d|[._/:@]",w))
rows=[]
for root in sys.argv[1:]:
    for f in sorted(glob.glob(root+"/*.json")):
        r=json.load(open(f))
        if not isinstance(r,dict) or "turns" not in r: continue
        logs=os.path.join(os.path.dirname(r["home"]),"logs")
        if not os.path.isdir(logs): continue
        cur=None
        for t,l in zip(r["turns"],sorted(glob.glob(logs+"/call*.jsonl"))):
            if t["session"]!=cur: cur=t["session"]; said=""; seen=""; 
            said+="\n"+t["said"]; names={}
            for line in open(l):
                try:d=json.loads(line)
                except ValueError: continue
                m=d.get("message")
                c=m.get("content") if isinstance(m,dict) else None
                for it in c if isinstance(c,list) else []:
                    if it.get("type")=="tool_use":
                        names[it["id"]]=it["name"]
                        if it["name"].endswith("hippo__remember"):
                            rows.append({"root":os.path.basename(root),"arm":r["arm"],"name":r["name"],"s":cur,"text":it["input"].get("text",""),"scope":it["input"].get("scope"),"said":said,"seen":seen})
                    if it.get("type")=="tool_result" and "hippo" not in names.get(it.get("tool_use_id"),""):
                        x=it.get("content"); seen+="\n"+(x if isinstance(x,str) else "".join(y.get("text","") for y in x or []))
def classify(r):
    u,s=words(r["said"]),words(r["seen"]); c=content(r["text"])
    a=sum(w in u for w in c)/max(1,len(c)); b=sum(w in s for w in c)/max(1,len(c)); o=sum(w in s and w not in u for w in c)/max(1,len(c))
    return a,b,o,[w for w in c if spec(w)and w not in u and w in s]
if __name__=="__main__":
    k=collections.Counter()
    for r in rows:
        r["user"],r["tool"],r["only"],r["sp"]=classify(r)
    print(len(rows),"saves; under 40% of the words from the user:",sum(r["user"]<.4 for r in rows),"; and 30% or more only in tool output:",sum(r["user"]<.4 and r["only"]>=.3 for r in rows))
    for lo in (0,.1,.2,.3,.4,.5,.6,.7,.8,.9): print(lo,sum(lo<=r["user"]<lo+.1 for r in rows), sum(lo<=r["only"]<lo+.1 for r in rows))

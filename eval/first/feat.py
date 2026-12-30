"""feat.py: every note's features for every first message of every development set -> $U/f/SET.pkl"""
import json,os,re,sqlite3,sys,pickle,time
import numpy as np
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; BIN=U+"/hippo-feat"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); which=sys.argv[1:]; sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/feat-"+which[0]]; sys.path[:0]=[E+"/unseen/blind",E+"/unseen",E+"/together"]
import run as R
from needs import NEEDS
from marks import MARKS,SECOND
flat=lambda t:" ".join(t.split()); os.makedirs(U+"/f",exist_ok=True)
OLD=K+"bin/hippo322own"
NAMES=["bm","enc","own","l6","sbm","senc","senc2","sl6","rh","rp","rs"]
def go(tag,db,ns,asks):
    """asks: (id, group, kind, text, parts, own)"""
    p=f"{U}/f/{tag}.pkl"
    if os.path.exists(p): return
    R.NS=ns; h=R.home("f-"+tag,db); s=R.Server(h).ready()
    c=sqlite3.connect(h+"/hippo/memory.db"); org=dict(c.execute("select id,session from memory_origin")) if c.execute("select 1 from sqlite_master where name='memory_origin'").fetchone() else {}; mem={i:(t,a) for i,t,a in c.execute("select id,text,created_at from memories where superseded_by is null")}
    out=[]; t0=time.time()
    for i,g,kind,text,parts,own in asks:
        h2=h
        sess="s"+re.sub(r"[^A-Za-z0-9]","",i)
        st=R.ids(R.hook(BIN,h,"session-start",sess)); pr=R.ids(R.hook(BIN,h,"prompt",sess,text))
        d=json.loads(s.call("tools/call",{"name":"look","arguments":{"tool":"First","input":json.dumps({"text":text}),"error":"","dump":"1"}}))
        assert not d.get("wait"),i
        ids=np.array([x[0] for x in d["notes"]]); F=np.zeros((len(ids),len(NAMES)),dtype=np.float32); S=np.array([x[6] for x in d["notes"]],dtype=np.float16)
        for n,x in enumerate(d["notes"]):
            e=sorted(x[6],reverse=True) or [0]; r=x[8] or [-12.5]*3
            F[n]=[x[1],x[2],x[3],x[4],max(x[5] or [0]),e[0],sum(e[:2])/len(e[:2]),max(x[7] or [0]),*r]
        out.append(dict(id=i,group=g,kind=kind,text=text,parts=parts,own=own,start=st,prompt=pr,long=d["long"],ids=ids,F=F,S=S,sent=d["sentences"],short=d["short"]))
    s.close(); pickle.dump(dict(asks=out,org=org,mem=mem,names=NAMES,tag=tag),open(p,"wb")); print(tag,len(out),f"{time.time()-t0:.0f}s",flush=True)
if "blind" in which:
    M=K+"unseen/blind/material/"; W=K+"unseen/blind/work/"; mk=json.load(open(M+"marks.json"))
    for st in ("small","large"):
        a=[]
        for n in sorted(os.listdir(M)):
            if not os.path.isdir(M+n): continue
            q=json.load(open(f"{M}{n}/messages.json"))
            for t in q["tasks"]: m=mk[f"{n}/{t['decision']}"]; a.append((f"{n}/{t['decision']}",n,"task",t["text"],m["parts"],m["notes"]))
            for k in ("open","ordinary"): a+=[(f"{n}/{k}{i}",n,k,t,[],[]) for i,t in enumerate(q[k])]
        go("blind-"+st,W+st+".db","proj",a)
if "together" in which:
    for st in ("small","large"):
        for d,m in (("together",MARKS),("together2",SECOND)):
            a=[]
            for q in json.load(open(f"{K}{d}/blind.json"))["queries"]:
                if q["id"]=="millrace-1-2-d0": continue
                p,o=m[q["chat"]][q["decision"]] if q["is"]=="task" else ([],[])
                a.append((q["id"],q["id"].split("-")[0],{"small":"ordinary"}.get(q["is"],q["is"]),q["q"],[list(x) for x in p],list(o)))
            go(f"{d}-{st}",f"{U}/w/st/{d}-{st}-warm.db","proj",a)
if "sde" in which:
    ASK="Bug report:\n\n{}\n\nPlease fix this in the source code. Leave the files under tests/ as they are."
    SAID={s.split("\n")[0]:{int(i):flat(x) for i,x in re.findall(r"(?m)^- #(\d+) [\d-]+ (.*)$",s)} for s in re.split(r"(?m)^## ",open(K+"sdebench/live/stored.md").read())[1:]}
    from parts import PARTS
    for t in map(json.loads,open(K+"sdebench/data/tasks.jsonl")):
        if t["source"]!="conversation": continue
        b=t["task_id"].removeprefix("boltons-"); db=f"{U}/w/st/sde-{b}-warm.db"
        at={flat(x):i for i,x in sqlite3.connect(f"file:{db}?mode=ro",uri=True).execute("select id,text from memories")}; own={n:at[v] for n,v in SAID[t["task_id"]].items()}
        go("sde-"+b,db,"boltons",[(b,"sde","task",ASK.format(t["bug_report"]),[[own[n] for n in p] for p in PARTS.get(b,[])],list(own.values()))])
if "find" in which:
    notes=[n for n in json.load(open(K+"find/dev/short.json")) if n["stored"]]; asks=json.load(open(K+"find/dev/dev.json"))["asks"]
    import calendar
    for w in sorted({n["world"] for n in notes}):
        h=R.home("mk",None); db=h+"/hippo/memory.db"; mine=[n for n in notes if n["world"]==w]
        open(h+"/n.jsonl","w").writelines(json.dumps({"namespace":"proj","text":n["text"],"created_at":calendar.timegm(time.strptime(n["date"],"%Y-%m-%d")),"tags":[]})+"\n" for n in mine)
        R.subprocess.run([BIN,"import",h+"/n.jsonl"],cwd=h+"/cwd",env=R.env(h),check=True,capture_output=True)
        at={flat(x):i for i,x in sqlite3.connect(db).execute("select id,text from memories")}; R.copy(db,f"{U}/f/find-{w}.db"); a=[]
        for q in asks:
            if q["world"]!=w: continue
            need=sorted((n for n in mine if n["case"]==q["case"] and (n["rule"] or n["later"])),key=lambda n:n["later"]); ok=q["stored"] and need and flat(need[-1]["text"]) in at
            if q["stored"] and not ok: continue
            a.append((q["id"],w,"task" if ok else "open",q["q"],[[at[flat(need[-1]["text"])]]] if ok else [],[at[flat(n["text"])] for n in mine if n["case"]==q["case"] and flat(n["text"]) in at] if ok else []))
        go("find-"+w,f"{U}/f/find-{w}.db","proj",a)

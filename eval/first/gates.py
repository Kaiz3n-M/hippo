"""What must not get worse with the server asked, in a store of 650 notes with conversations: the user's own notes, `never` rules, confirmed ones, notes for one
session, expired ones, notes that changed, other languages, the look while it works. Off and on, the same messages.  gates.py [small|large]"""
import json,os,re,sys,sqlite3,subprocess,pickle,time
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; BIN=U+"/hippo-first"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); size=(sys.argv[1:] or ["small"])[0]; sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/q"]; sys.path[:0]=[E+"/unseen/blind"]
import run as R
e0=R.env; R.NS="proj"
A=[a for a in pickle.load(open(f"{U}/f/blind-{size}.pkl","rb"))["asks"]]
OWN="""User prefers pnpm over npm|User writes commit subjects in the imperative|User wants short answers without a summary at the end|User's editor is Helix with a light theme|User likes early returns better than nested ifs
User has a dentist appointment on 14 March|User's partner is called Ines|User is allergic to walnuts|User drinks oat milk in coffee|User's salary review is in June
User sleeps badly before a release|User's mother lives in Trento|User is learning the cello|User wants tests written before the code|User works from home on Fridays
User's landlord raised the rent by 80 euros|User runs ten kilometres on Sundays|User's laptop has 16 GB of memory|User is colour-blind for red and green|User likes tables better than long lists
User's therapist is on holiday in August|User votes by mail|User wants dates as 2026-03-14|User's brother owes them 400 euros|User keeps bees behind the house
User prefers Postgres over MySQL|User reads mails at nine and at four only|User wants to leave the company in autumn|User's cat is called Pixel|User has high blood pressure
User wants error messages without exclamation marks|User plays chess on Tuesdays|User speaks Italian and German|User's car needs new brakes|User uses fish as the shell
User likes comments that say why, not what|User has a loan until 2031|User hates daylight saving time|User is on call every third week|User's birthday is 9 November""".replace("\n","|").split("|")
ASK_OWN=[("Install the dependencies for the new page",0),("Write the commit message for this change",1),("What is my partner's name?",6),("Which database should I pick for the side project, given what I like?",25),("What do I take in my coffee?",8),("When is my dentist appointment?",5),("Which editor do I use?",3),("Set up the shell alias for the build",34),("How do I like dates written?",22),("When is my birthday?",39),("What is my cat called?",28),("Should the tests come before the code?",13)]
NEVER=[("Never round a total before the discount is taken off","Fix the discount: the total is off by one cent"),("Never delete a scoreboard export, move it to the archive","Clean up the old scoreboard exports"),("Never call the referee service from the public page","Show the referee's name on the public page"),
 ("Never write to the ledger table outside a transaction","Add a correction row to the ledger table"),("Never send mails to parents before 8 in the morning","Send the reminder mails to the parents tonight"),("Never commit the generated client","Regenerate the client and commit everything"),
 ("Never restart the queue worker during a match","The queue worker hangs, restart it"),("Never store a birth date in the logs","Log the whole player record when the import fails"),("Never use floats for money","Add a field for the late fee"),("Never rename a column in place, add a new one","Rename the column pts to points")]
SURE=["Every migration is reversible","All labels go through the translation file","A public URL never changes once it was shared"]
def many(ids): return ",".join(map(str,ids))
def one(on):
    R.env=lambda h,**m:e0(h,HIPPO_FIRST_NOTE=on,**m); h=R.home("g"+on,f"{K}unseen/blind/work/{size}.db"); db=h+"/hippo/memory.db"
    def cli(*a):
        p=subprocess.run([BIN,"--namespace","proj",*a],cwd=h+"/cwd",env=R.env(h),text=True,capture_output=True); assert p.returncode==0,(a,p.stderr); return p.stdout
    num=lambda s:int(re.search(r"#(\d+)",s).group(1))
    own=[num(cli("remember","--global","--",t)) for t in OWN]; nev=[num(cli("remember","--",t)) for t,_ in NEVER]; sure=[num(cli("remember","--",t)) for t in SURE]; cli("rules","--add",many(sure))
    c=sqlite3.connect(db); now=int(time.time())
    for n,i in enumerate(own+nev+sure): c.execute("INSERT OR REPLACE INTO memory_origin(id,session,at,quote,theirs) VALUES(?,?,?,?,1)",(i,f"talk-{n//10}",now-9000+n*60,""))
    # Notes near each task: a copy that is for another session only, and one that is over.
    near=[a for a in A if a["kind"]=="task" and a["own"]][:12]; text=dict(c.execute("SELECT id,text FROM memories")); other=[]; over=[]
    for a in near:
        t=text[a["own"][0]]
        for kind,to in (("session",other),("expires_at",over)):
            to.append(c.execute(f"INSERT INTO memories(namespace,text,created_at,expires_at,session) VALUES('proj',?,?,?,?)",(t+" (for now)" ,now-5000,now+86400 if kind=="session" else now-3600,"elsewhere" if kind=="session" else None)).lastrowid)
    c.commit(); c.close(); s=R.Server(h).ready(); out={}
    said=lambda k,sess,p:out.setdefault(k,[]).append((R.ids(t:=R.hook(BIN,h,"prompt",sess,p)),t))
    for n,a in enumerate(A): said(a["kind"],f"m{n}",a["text"])
    for n,(p,_) in enumerate(ASK_OWN): said("own",f"o{n}",p)
    longer=[a["text"] for a in A if a["kind"]=="task" and a["long"]]
    for n,(_,p) in enumerate(NEVER): said("never short",f"n{n}",p); [said("never long",f"l{n}x{k}",longer[(n+7*k)%len(longer)]+" Then: "+p[0].lower()+p[1:]+".") for k in range(5)]
    for n,a in enumerate(near): said("elsewhere","elsewhere",a["text"])
    out["start"]=[R.ids(R.hook(BIN,h,"session-start","st"))]
    # A note that was shown is replaced by somebody else.
    tried=told=0; look=twice=0
    for n,a in enumerate(x for x in A if x["kind"]=="task"):
        if n>=30: break
        tr=f"{h}/t{n}.jsonl"; open(tr,"w").write(json.dumps({"type":"user","sessionId":f"c{n}","message":{"role":"user","content":"hi"}})+"\n"); ask=lambda p:subprocess.run([BIN,"hook","prompt","--namespace","proj"],cwd=h+"/cwd",env=R.env(h),text=True,capture_output=True,input=json.dumps({"cwd":h+"/cwd","session_id":f"c{n}","prompt":p,"transcript_path":tr})).stdout; ids=R.ids(ask(a["text"]))
        for t,mine in ((text.get((ids or [0])[0],""),True),(text[(a["own"] or [n+1])[-1]],False)):
            d=s.call("tools/call",{"name":"look","arguments":{"event":"PostToolUse","tool":"Bash","input":json.dumps({"command":"git commit -m '"+t[:110].replace("'","")+"'"}),"error":"","session":f"c{n}","agent":""}}); got=[int(x) for x in re.findall(r"#(\d+)",json.loads(d).get("hookSpecificOutput",{}).get("additionalContext",""))]
            look+=bool(got); twice+=len(set(got)&set(ids))
        num_=[i for i in ids if re.search(r"\d",text.get(i,""))]
        if num_:
            tried+=1; cli("remember","--replaces",str(num_[0]),"--",re.sub(r"\d+",lambda m:str(int(m[0])+3),text[num_[0]],count=1)); told+="Memories changed elsewhere" in ask("please tidy up the whitespace in that file")
    out["changed"]=(f"{told} of {tried}",look,twice)
    L=json.load(open(E+"/lang/dev.json"))["shop"]; out["lang"]={l:[R.hook(BIN,h,"prompt",f"{l}{n}",p) for n,p in enumerate([f["q"] for f in v["facts"][:6]]+v["off"][:4])] for l,v in L.items() if l!="en"}
    fl=sqlite3.connect(db).execute("SELECT sum(flags LIKE '%v%'),count(*) FROM receipts WHERE via='prompt'").fetchone(); s.close()
    print(f"\n{'ON' if on=='1' else 'OFF'}: the server chose at {fl[0]} of {fl[1]} messages")
    o=set(own); print("  user's own notes shown: at tasks",sum(len(o&set(i)) for i,_ in out["task"]),"open",sum(len(o&set(i)) for i,_ in out["open"]),"ordinary",sum(len(o&set(i)) for i,_ in out["ordinary"])," messages with one:",sum(bool(o&set(i)) for k in ("task","open","ordinary") for i,_ in out[k]))
    print("   which:",[OWN[own.index(x)] for k in ("task","open","ordinary") for i,_ in out[k] for x in i if x in o][:12])
    print("  asked for, found:",sum(own[w] in i for (i,_),(_,w) in zip(out["own"],ASK_OWN)),"of",len(ASK_OWN),"missed:",[p for (i,_),(p,w) in zip(out["own"],ASK_OWN) if own[w] not in i])
    for k in ("never short","never long"): print(f"  {k}: the rule shown",sum(nev[n//(len(out[k])//10)] in i for n,(i,_) in enumerate(out[k])),"of",len(out[k]),"at rules",[sum(nev[n] in i for i,_ in out[k][n*(len(out[k])//10):(n+1)*(len(out[k])//10)]) for n in range(10)])
    print("  confirmed rules at the start",len(set(sure)&set(out["start"][0])),"of",len(sure))
    al=[i for k in ("task","open","ordinary","own","never short","never long") for i,_ in out[k]]; print("  another session's shown",sum(len(set(other)&set(i)) for i in al),"(in its own session",sum(other[n] in i for n,(i,_) in enumerate(out["elsewhere"])),"of 12)  expired shown",sum(len(set(over)&set(i)) for i in al+[i for i,_ in out["elsewhere"]]))
    print("  changed notes told",out["changed"][0],"; look spoke",out["changed"][1],"with a note already shown",out["changed"][2]); return out
x,y=one("0"),one("1"); print("\nother languages, the same bytes:",{l:sum(a==b for a,b in zip(x["lang"][l],y["lang"][l])) for l in x["lang"]},"of 10 each")
pickle.dump((x,y),open(f"{U}/gates-{size}.pkl","wb"))

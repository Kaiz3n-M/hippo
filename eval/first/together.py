"""Hooks and two servers write at the same time: is every note there, with its vectors, and does no session get a note twice?"""
import os,sys,re,json,pickle,sqlite3,time
from concurrent.futures import ThreadPoolExecutor as Pool
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; BIN=U+"/hippo-first"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); on=(sys.argv[1:] or ["1"])[0]; sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/q"]; sys.path[:0]=[E+"/unseen/blind"]
import run as R
e0=R.env; R.env=lambda h,**m:e0(h,HIPPO_FIRST_NOTE=on,**m); R.NS="proj"
A=[a["text"] for a in pickle.load(open(U+"/f/blind-small.pkl","rb"))["asks"] if a["kind"]!="open"]
h=R.home("c",f"{K}unseen/blind/work/small.db"); s=[R.Server(h).ready(),R.Server(h).ready()]; N=60
W=["copper","walnut","saffron","granite","linen","amber","cobalt","juniper","marble","velvet"]
name=lambda i:f"{W[i%10]}{W[(i//10)%10]}{i}"
def hook(i):
    r=R.hook(BIN,h,"prompt",f"save{i%6}",f"Remember that the {name(i)} service listens on port {4000+i}"); return "hippo saved" in r
def ask(i): return (i%6,R.ids(R.hook(BIN,h,"prompt",f"ask{i%6}",A[i%len(A)])))
def tool(k):
    for i in range(N//2): s[k].call("tools/call",{"name":"remember","arguments":{"text":f"The {name(500+100*k+i)} queue holds {7000+100*k+i} jobs at most"}})
with Pool(10) as p:
    T=[p.submit(tool,0),p.submit(tool,1)]; H=[p.submit(hook,i) for i in range(N)]; Q=[p.submit(ask,i) for i in range(N)]
    said=sum(x.result() for x in H); [t.result() for t in T]; asked=[q.result() for q in Q]
for x in s: x.ready()
c=sqlite3.connect(h+"/hippo/memory.db"); t="\n".join(r[0] for r in c.execute("SELECT text FROM memories WHERE superseded_by IS NULL"))
bare=c.execute("SELECT count(*) FROM memories WHERE superseded_by IS NULL AND (enc IS NULL OR enc2 IS NULL)").fetchone()[0]
twice=sum(len(v)-len(set(v)) for v in ([i for k,ids in asked if k==j for i in ids] for j in range(6)))
print(f"on={on}: hooks said saved {said}/{N}, there {sum(name(i)+' ' in t for i in range(N))}/{N}; tools {sum(name(500+100*k+i)+' ' in t for k in (0,1) for i in range(N//2))}/{N}; without a vector {bare}; asked {len(asked)}, with notes {sum(bool(x[1]) for x in asked)}, a note twice in a session {twice}; {c.execute('PRAGMA integrity_check').fetchone()[0]}")
[x.close() for x in s]

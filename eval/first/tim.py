"""Time of a prompt: the hook alone as today, and hook + server asked at once (when both are done)."""
import os,sys,time,json,re,pickle,statistics as st
from concurrent.futures import ThreadPoolExecutor
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; OLD=K+"bin/hippo033rel"; BIN=U+"/hippo-first"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/tim"]; sys.path[:0]=[E+"/unseen/blind"]
import run as R
e0=R.env; pool=ThreadPoolExecutor(2)
A=[a for a in pickle.load(open(U+"/f/blind-small.pkl","rb"))["asks"]]; pick=[a for i,a in enumerate(A) if a["kind"]!="open"][::5]
for n,db in (("650","small"),("1,650","large"),("10,000","ten")):
    R.NS="proj"; h=R.home("t-"+n,f"{K}unseen/blind/work/{db}.db"); 
    R.env=lambda h,**m:e0(h,HIPPO_FIRST="1",**m); s=R.Server(h).ready(); T={"today":[],"new":[],"server":[]}; by={k:([],[]) for k in T}
    for r in range(3):
        for i,a in enumerate(pick):
            for w in (("today","new") if (i+r)%2 else ("new","today")):
                sess=f"{w}{r}x{i}"; t=time.perf_counter()
                if w=="today": R.env=e0; R.hook(BIN,h,"prompt",sess,a["text"])
                else:
                    R.env=lambda h,**m:e0(h,HIPPO_FIRST="1",**m); y=pool.submit(lambda:(s.asked(sess,a["text"]),time.perf_counter()-t)[1]); R.hook(BIN,h,"prompt",sess,a["text"]); by["server"][a["long"]].append(1e3*y.result())
                by[w][a["long"]].append(1e3*(time.perf_counter()-t))
    s.close(); print(n,"notes:"," | ".join(f"{w} short {st.median(v[0]):.0f} long {st.median(v[1]):.0f} p90 {sorted(v[0]+v[1])[int(.9*len(v[0]+v[1]))]:.0f}" for w,v in by.items()),flush=True)

"""Time of a prompt: the hook as before, with the running server asked, with one that hangs, one that still loads and none. In turns, long and short apart."""
import signal,os,sys,time,json,re,pickle,statistics as st
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; BIN=U+"/hippo-first"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/q"]; sys.path[:0]=[E+"/unseen/blind"]
import run as R
e0=R.env; env=lambda on:(lambda h,**m:e0(h,HIPPO_FIRST_NOTE=on,**m))
A=pickle.load(open(U+"/f/blind-small.pkl","rb"))["asks"]; pick=[a for a in A if a["kind"]!="open"][::5]
q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))]
for n,db in (("650","small"),("1,650","large"),("10,000","ten")):
    R.NS="proj"; h=R.home("t",f"{K}unseen/blind/work/{db}.db"); R.env=env("1"); s=R.Server(h).ready(); by={k:([],[]) for k in ("0","1")}
    def go(names):
        for r in range(3):
            for i,a in enumerate(pick):
                for w in (names if (i+r)%2 else names[::-1]):
                    R.env=env(w[0]); t=time.perf_counter(); R.hook(BIN,h,"prompt",f"{w}{r}x{i}",a["text"]); by.setdefault(w,([],[]))[a["long"]].append(1e3*(time.perf_counter()-t))
    go(["0","1"]); os.kill(s.p.pid,signal.SIGSTOP); go(["0 beside hung","1 hung"]); os.kill(s.p.pid,signal.SIGCONT); s.close(); go(["0 none","1 no server"])
    for r in range(8):
        for i,a in enumerate(pick[:4]):
            for w in ("0 beside loading","1 loading"):
                s=R.Server(h); R.env=env(w[0]); t=time.perf_counter(); R.hook(BIN,h,"prompt",f"{w[0]}l{r}x{i}",a["text"]); by.setdefault(w,([],[]))[a["long"]].append(1e3*(time.perf_counter()-t)); s.close()
    print(n,"notes:","\n   ".join(f"{dict([('0','off'),('1','on')]).get(w,w)} short {st.median(v[0]):.0f} long {st.median(v[1]):.0f} p95 {q(v[0],.95):.0f}/{q(v[1],.95):.0f}" for w,v in by.items()),flush=True)

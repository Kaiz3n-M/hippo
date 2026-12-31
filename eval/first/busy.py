"""How often the server's answer comes in time on a busy computer, and how long the hook takes: N programs that count beside it.  busy.py N..."""
import os,sys,time,pickle,sqlite3,subprocess,statistics as st
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; BIN=U+"/hippo-first"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); NS_=[int(x) for x in sys.argv[1:]]; sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/q"]; sys.path[:0]=[E+"/unseen/blind"]
import run as R
e0=R.env; A=[a for a in pickle.load(open(U+"/f/blind-small.pkl","rb"))["asks"] if a["kind"]=="task"]; R.NS="proj"
for n in NS_:
    R.env=lambda h,**m:e0(h,HIPPO_FIRST_NOTE="1",**m); h=R.home("b",f"{K}unseen/blind/work/small.db"); s=R.Server(h).ready()
    P=[subprocess.Popen([sys.executable,"-c","while 1: pass"]) for _ in range(n)]; time.sleep(2); T={}; v={}
    for i,a in enumerate(A):
        for on in "01":
            R.env=lambda h,**m:e0(h,HIPPO_FIRST_NOTE=on,**m); t=time.perf_counter(); R.hook(BIN,h,"prompt",f"b{on}{i}",a["text"]); T.setdefault((a["long"],on),[]).append(1e3*(time.perf_counter()-t))
        c=sqlite3.connect(h+"/hippo/memory.db"); f=c.execute("select flags from receipts where via='prompt' and session=?",(f"b1{i}",)).fetchone(); v[i]=f is None or "v" in f[0]; c.close()
    for p in P: p.kill(); p.wait()
    s.close()
    print(f"{n} busy programs, load {os.getloadavg()[0]:.0f}: "+"; ".join(f"{'long' if l else 'short'} chosen by the server {sum(v[i] for i,a in enumerate(A) if a['long']==l)} of {sum(a['long']==l for a in A)}, {st.median(T[l,'0']):.0f} to {st.median(T[l,'1']):.0f} ms" for l in (False,True)),flush=True)

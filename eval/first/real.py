"""real.py TAG...: the trial build itself, the hook with a server running, on the stores of feat.py -> f/TAG.real.pkl"""
import json,os,re,sys,pickle,time,glob
U=os.environ["FIRST_WORK"]; K=os.environ["FIRST_KEEP"]; E=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode=True; BIN=U+"/hippo-first"; os.environ.update(BLIND_MODELS=K+"models",BLIND_BIN=BIN); which=sys.argv[1:]; sys.argv[1:]=["run",E+"/unseen/blind/example",U+"/q"]; sys.path[:0]=[E+"/unseen/blind"]
import run as R
# A socket's path is short: the homes have short names.
ON=os.environ.get("REAL","real")
e0=R.env; R.env=lambda h,**m:e0(h,HIPPO_FIRST_NOTE="0" if ON=="off" else "1",**m)
def db(tag):
    if tag.startswith("blind"): return f"{K}unseen/blind/work/{tag[6:]}.db"
    if tag.startswith("find"): return f"{U}/f/{tag}.db"
    return f"{U}/w/st/{tag}-warm.db"
for pat in which:
    for f in sorted(glob.glob(f"{U}/f/{pat}.pkl")):
        if f.endswith(".real.pkl"): continue
        tag=os.path.basename(f)[:-4]; d=pickle.load(open(f,"rb")); R.NS="boltons" if tag.startswith("sde") else "proj"; h=R.home(str(os.getpid()%1000),db(tag)); s=R.Server(h).ready(); out={}
        for a in d["asks"]:
            sess="s"+re.sub(r"[^A-Za-z0-9]","",a["id"]); R.hook(BIN,h,"session-start",sess)
            t=R.hook(BIN,h,"prompt",sess,a["text"]); out[a["id"]]=(R.ids(t),t)
        s.close(); pickle.dump(out,open(f"{U}/f/{tag}.{ON}.real.pkl","wb")); print(tag,len(out),flush=True)

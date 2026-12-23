import pathlib,re,time,collections
from enc import *
H=json.load(open(S+"d/hints.json")); STOP=set("the a an and or of to in on for with is are was were at by from its his her their every each that this has have it as be not".split())
def inv(owner,text,chat):
    w=[x for x in re.findall(r"[A-Za-z][A-Za-z\-]{3,}",text) if x.lower() not in STOP and x not in owner.split() and not x.startswith(owner)]
    k=max(w,key=len).lower() if w else "note"
    return ("note" if chat else owner.lower().replace(" ","_").replace("'","")) + "." + k
def keys():
    K={}
    for f,c in((str(pathlib.Path(__file__).resolve().parent.parent/"ask/fill.jsonl"),0),(S+"d/chat.jsonl",1)):
        for l in open(f): d=json.loads(l); K[d["text"]]=inv(d["owner"],d["text"],c)
    for n in "AB":
        for m in json.load(open(S+f"d/{n}.json"))["memories"]: K[m["text"]]=m["key"]
    return K
def form(t,v,K):
    b=H[t][0] if "h" in v else t
    return K[t].replace("."," ").replace("_"," ")+": "+b if "k" in v else b
VAR=["r","k","h","kh"]
if __name__=="__main__":
    K=keys(); T=list(H); Qs=sorted({q["q"] for n in "AB" for q in json.load(open(S+f"d/{n}.json"))["queries"]})
    json.dump({"T":T,"Q":Qs},open(S+"d/order.json","w")); os.makedirs(S+"vec",exist_ok=True)
    for e in sys.argv[1:] or M:
        if os.path.exists(S+f"vec/{e}.npz"): continue
        t0=time.time(); E=Enc(e); F_={v:[form(t,v,K) for t in T] for v in VAR}; u=list({s for l in F_.values() for s in l}); V=E(u); at={s:i for i,s in enumerate(u)}
        np.savez(S+f"vec/{e}.npz",q=E(Qs,True),**{v:V[[at[s] for s in F_[v]]] for v in VAR}); print(e,len(u),V.shape[1],round(time.time()-t0),"s",flush=True); del E

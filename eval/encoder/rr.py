"""Reranker scores for every pair an encoder's 60 nearest need, checked against hippo's own."""
import pickle,time
from embed import *
from transformers import AutoModelForSequenceClassification
D=S+"hippo/models/cross-encoder__ms-marco-MiniLM-L6-v2"
def scores(pairs,dev="mps",bs=128):
    t=Tokenizer.from_file(D+"/tokenizer.json"); t.no_padding(); t.enable_truncation(128)
    m=AutoModelForSequenceClassification.from_pretrained(D,dtype=torch.float32,use_safetensors=True,attn_implementation="eager").to(dev).eval(); out=[0]*len(pairs)
    o=sorted(range(len(pairs)),key=lambda i:len(pairs[i][0])+len(pairs[i][1]))
    with torch.no_grad():
        for a in range(0,len(o),bs):
            ix=o[a:a+bs]; e=t.encode_batch([pairs[i] for i in ix]); n=max(len(x.ids) for x in e)
            f=lambda g:torch.tensor([g(x)+[0]*(n-len(x.ids)) for x in e],device=dev)
            l=m(input_ids=f(lambda x:x.ids),token_type_ids=f(lambda x:x.type_ids),attention_mask=f(lambda x:[1]*len(x.ids))).logits[:,0].cpu().numpy()
            for i,y in zip(ix,l): out[i]=float(y)
    return out
def near(V,O,x,key,n):
    ix=np.array([O[x.text[m]] for m in x.ids]); s=V[key][ix]@V["q"][O["?"+x.q]]; k=np.argsort(-s,kind="stable")[:n]; return s,k
def order():
    d=json.load(open(S+"d/order.json")); return {**{t:i for i,t in enumerate(d["T"])},**{"?"+q:i for i,q in enumerate(d["Q"])}}
if __name__=="__main__":
    O=order(); P=S+"d/rr.pkl"; C=pickle.load(open(P,"rb")) if os.path.exists(P) else {}; need=set(); chk=[]
    X=[x for s in sys.argv[1:] for n in STORES[s] for x in load(n)]
    for x in X: chk+=[((x.q,k["text"]),k["rr"]) for k in list(x.c.values())[:3] if k["rr"] is not None]
    ks=[k for x in X for k in []]
    for e in M:
        V=dict(np.load(S+f"vec/{e}.npz"))
        for x in X:
            for v in VAR:
                _,k=near(V,O,x,v,60)
                for j in k:
                    t=x.text[x.ids[j]]
                    if x.c.get(x.ids[j],{}).get("rr") is None: need.add((x.q,H[t][int(x.asks)]))
    need=[p for p in need if p not in C]; print("pairs",len(need),flush=True); t=time.time()
    c=chk[::7]; s=scores([p for p,_ in c]); print("largest difference from hippo's own scores over",len(c),max(abs(a-b) for a,(_,b) in zip(s,c)))
    C.update(zip(need,scores(need))); pickle.dump(C,open(P,"wb")); print(round(time.time()-t),"s")

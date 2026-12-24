"""The clause classifier of src/passing.rs in Python, to fit it. Needs numpy."""
import json,struct,re,unicodedata,numpy as np,sys
D=sys.argv[1] if len(sys.argv)>1 else "../../agentD/models/minishlab__potion-base-8M"
f=open(D+"/model.safetensors","rb");n=struct.unpack("<Q",f.read(8))[0];h=json.loads(f.read(n));t=h["embeddings"];a,b=t["data_offsets"];f.seek(8+n+a)
E=np.frombuffer(f.read(b-a),{"F32":"<f4","F16":"<f2"}[t["dtype"]]).reshape(t["shape"]).astype("f4")
V=json.load(open(D+"/tokenizer.json"))["model"]["vocab"]
def toks(s):
    s="".join(c for c in unicodedata.normalize("NFD",s.lower().replace("\u2019","'")) if unicodedata.category(c)!="Mn"); o=[]
    for w in re.findall(r"\w+|[^\w\s]",s.replace("_"," _ ")):
        i=0;p=[]
        while i<len(w):
            j=len(w)
            while j>i and (("##" if i else "")+w[i:j]) not in V: j-=1
            if j==i: p=[];break
            p.append(V[("##" if i else "")+w[i:j]]);i=j
        o+=p
    return o
def emb(s):
    k=toks(s)
    if not k: return np.zeros(E.shape[1],"f4")
    v=E[k].mean(0); return v/(np.linalg.norm(v)+1e-9)
SPLIT=re.compile(r"(?<=[.!?;])\s+|\n+| [-\u2013] |\s*\u2014\s*|,\s+(?=(?:so|and|but|because|cos|since|also|btw|which|as|please|plz|pls|can|could|just|then)\b)|\s+(?=(?:because|cuz|cos)\b)|: ")
def clauses(m):
    return [c.strip() for c in SPLIT.split(m) if c and len(c.split())>=3]
W="always never usually every each prefer like hate we i my our us they you he she it moved switched changed now since last month week year today yesterday just still runs run lives uses use is are was were only no not don't can't must should rule by hand nobody everyone anyone who whoever because so can could please pls add fix write explain make why how what this that these there here tomorrow monday friday keep reads read whenever when if any all from until anymore instead one same have has been got get gets going think maybe probably seems looks".split()
def feats(c):
    w=re.findall(r"[a-z']+",c.lower().replace("\u2019","'")); S=set(w)
    x=[float(k in S) for k in W]+[float(bool(w) and w[0]==k) for k in W]
    x+=[float("?" in c),min(len(w),40)/40,float(any(k.endswith("ed") for k in w)),float(any(k.endswith("ing") for k in w)),float(bool(re.search(r"[A-Z][a-z]+",c[1:]))),float(bool(re.search(r"\d",c)))]
    return x
def X(cs): return np.array([np.concatenate([emb(c)*3,np.array(feats(c))*.7,[1]]) for c in cs])
def label(c,l):
    if not l: return 0
    a,b=re.findall(r"\w+",c.lower()),re.findall(r"\w+",l.lower())
    A=" ".join(a);B=" ".join(b)
    return int(A in B or B in A or sum(x in b for x in a)/max(1,len(a))>.75 and len(a)>4)
def fit(X,y,l2=3.0,it=400,lr=1.0):
    w=np.zeros(X.shape[1]); cw=np.where(y==1,(y==0).sum()/(y==1).sum(),1.0); cw/=cw.mean()
    L=(X**2).sum(1).max()/4*cw.max()
    for _ in range(it*5):
        p=1/(1+np.exp(-X@w)); g=(X.T@((p-y)*cw)+l2*np.r_[w[:-1],0])/len(y); w-=g*2
    return w

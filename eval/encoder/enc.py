"""Sentence vectors, cached by text. Text cut at 128 tokens, as hippo's reranker does."""
import json,sys,os,numpy as np,torch,torch.nn.functional as F
from tokenizers import Tokenizer
from safetensors.torch import load_file
from store import *
torch.set_num_threads(4)
R="Represent this sentence for searching relevant passages: "
M={"minilm":("sentence-transformers__all-MiniLM-L6-v2","mean","",""),"leafir":("MongoDB__mdbr-leaf-ir","mean",R,""),"leafmt":("MongoDB__mdbr-leaf-mt","mean",R,""),
"bge":("BAAI__bge-small-en-v1.5","cls",R,""),"e5":("intfloat__e5-small-v2","mean","query: ","passage: "),"arcxs":("Snowflake__snowflake-arctic-embed-xs","cls",R,""),
"arcs":("Snowflake__snowflake-arctic-embed-s","cls",R,""),"gran":("ibm-granite__granite-embedding-30m-english","cls","",""),"granr2":("ibm-granite__granite-embedding-small-english-r2","cls","",""),
"gte":("thenlper__gte-small","mean","",""),"blink":("minishlab__blink-8M","static","",""),"winz":("kyr0__Winzling-Embed-a8m-64k","onnx","","")}
class Enc:
    def __init__(s,name,dev="mps"):
        d,s.pool,s.qp,s.dp=M[name]; d=S+"m/"+d; s.t=Tokenizer.from_file(d+"/tokenizer.json"); s.t.no_padding(); s.dev=dev; s.dense=None
        c=json.load(open(d+"/config.json")); s.pad=c.get("pad_token_id") or 0
        if s.pool=="static":
            s.t.no_truncation(); s.w=load_file(d+"/model.safetensors"); s.w=s.w[[k for k in s.w if "embed" in k][0]].float().numpy(); s.unk=s.t.token_to_id("[UNK]"); return
        s.t.enable_truncation(128)
        if s.pool=="onnx":
            import onnxruntime as ort; o=ort.SessionOptions(); o.intra_op_num_threads=4; s.s=ort.InferenceSession(d+"/onnx/model_uint4.onnx",o,providers=["CPUExecutionProvider"]); return
        from transformers import AutoModel
        s.m=AutoModel.from_pretrained(d,dtype=torch.float32,use_safetensors=True,trust_remote_code=False,attn_implementation="eager").to(dev).eval()
        if os.path.exists(d+"/2_Dense/model.safetensors"): s.dense={k:v.to(dev) for k,v in load_file(d+"/2_Dense/model.safetensors").items()}
    @torch.no_grad()
    def __call__(s,texts,query=False,bs=64):
        p=s.qp if query else s.dp; out=[None]*len(texts); order=sorted(range(len(texts)),key=lambda i:len(texts[i]))
        for a in range(0,len(order),bs):
            ix=order[a:a+bs]; e=s.t.encode_batch([p+texts[i] for i in ix],add_special_tokens=s.pool!="static")
            if s.pool=="static":
                v=np.stack([s.w[[t for t in x.ids if t!=s.unk] or [0]].mean(0) for x in e])
            else:
                n=max(len(x.ids) for x in e); ids=np.full((len(ix),n),s.pad,np.int64); m=np.zeros_like(ids)
                for r,x in enumerate(e): ids[r,:len(x.ids)]=x.ids; m[r,:len(x.ids)]=1
                if s.pool=="onnx":
                    names={i.name for i in s.s.get_inputs()}; h=s.s.run(None,{k:v for k,v in {"input_ids":ids,"attention_mask":m,"token_type_ids":np.zeros_like(ids)}.items() if k in names})[0]
                    v=h if h.ndim==2 else (h*m[...,None]).sum(1)/m.sum(1,keepdims=True)
                else:
                    mt=torch.tensor(m,device=s.dev); h=s.m(input_ids=torch.tensor(ids,device=s.dev),attention_mask=mt).last_hidden_state
                    v=h[:,0] if s.pool=="cls" else (h*mt[...,None]).sum(1)/mt.sum(1,keepdim=True)
                    if s.dense: v=v@s.dense["linear.weight"].T+s.dense.get("linear.bias",0)
                    v=v.cpu().numpy()
            v=v/np.linalg.norm(v,axis=1,keepdims=True)
            for i,y in zip(ix,v): out[i]=y
        return np.array(out,np.float32)

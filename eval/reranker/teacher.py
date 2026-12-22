"""Scores of a larger public cross-encoder (an encoder with a one-number head:
it writes no text). teacher.py eval DUMPS FOLDER | teacher.py label FOLDER GROUPS OUT.npy"""
import sys, json, numpy as np, torch
from transformers import AutoModelForSequenceClassification, AutoTokenizer
import replay as R


def scorer(folder, bs=128):
    t = AutoTokenizer.from_pretrained(folder)
    m = AutoModelForSequenceClassification.from_pretrained(folder, dtype=torch.float16, use_safetensors=True).to("mps").eval()

    @torch.no_grad()
    def f(P):
        U = {p: i for i, p in enumerate(dict.fromkeys(P))}
        L = list(U); order = np.argsort([len(q) + len(d) for q, d in L]); out = np.zeros(len(L), np.float32)
        for s in range(0, len(L), bs):
            ix = order[s:s + bs]
            e = t([L[i][0] for i in ix], [L[i][1] for i in ix], padding=True, pad_to_multiple_of=8, truncation=True, max_length=160, return_tensors="pt").to("mps")
            out[ix] = m(**e).logits[:, 0].float().cpu().numpy()
            if s // bs % 200 == 0: print(s, len(L), flush=True)
        return out[[U[p] for p in P]]
    return f


if sys.argv[1] == "eval":
    rows = R.load(sys.argv[2], R.SETS + R.CROSS); P = R.pairs(rows)
    for f in sys.argv[3:]:
        s = scorer(f)(P); assert np.isfinite(s).all()
        R.attach(rows, s); print(f, "tuned", R.tune(rows), flush=True)
else:
    P = [(g["q"], d) for g in map(json.loads, open(sys.argv[3])) for d in g["docs"]]
    np.save(sys.argv[4], scorer(sys.argv[2])(P))

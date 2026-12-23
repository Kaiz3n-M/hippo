"""bake.py BASE MODEL[@ALPHA] SCALE OFFSET OUT: the folder hippo loads with
--reranker, with the mix, the scale and the offset folded into the weights."""
import sys
import model as M
base, spec, a, b, out = sys.argv[1:]
f, _, al = spec.partition("@")
m, _ = M.load(f)
if al:
    p, w = M.load(base)[0].state_dict(), m.state_dict()
    m.load_state_dict({k: p[k] + float(al) * (w[k] - p[k]) for k in w})
M.save(m, base, out, float(a), float(b))

"""Development results by replay.
evaluate.py DUMPS BASE MODEL[@ALPHA] ...   ALPHA mixes the weights with BASE's
(0 = BASE, 1 = MODEL). Prints delivered of 323, off-topic silent of 46, near
misses silent of 82, wrong-store silent of 902: at the folder's own scale, and
with scale and offset tuned to keep the silence (near misses at 50, 58, 62).
Scores are cached beside the model."""
import sys, hashlib, pathlib
import numpy as np
from safetensors.torch import load_file
import model as M, replay as R


def scores(dumps, base, spec, P):
    f, _, al = spec.partition("@")
    c = pathlib.Path(f) / f"dev_{al or 1}.npy"
    if c.exists() and len(x := np.load(c)) == len(P): return x
    m, t = M.load(f)
    if al:
        b, w = M.load(base)[0].state_dict(), m.state_dict()
        m.load_state_dict({k: b[k] + float(al) * (w[k] - b[k]) for k in w})
    m.to(M.DEV); x = M.score(m, t, P); np.save(c, x)
    return x


def diff(rows, a, b):
    """Answers gained and lost."""
    k = R.kinds(rows) == "ans"
    return int(((b > a) & k).sum()), int(((b < a) & k).sum())


if __name__ == "__main__":
    dumps, base, *specs = sys.argv[1:]
    rows = R.load(dumps, R.SETS + R.CROSS); P = R.pairs(rows)
    R.attach(rows, scores(dumps, base, base, P)); ref = R.outcomes(rows)
    for s in specs:
        R.attach(rows, scores(dumps, base, s, P))
        print(s, "as is", R.totals(rows, o := R.outcomes(rows)), "size %.1f" % R.reply_size(rows), "gained %d lost %d" % diff(rows, ref, o), *(f"| near>={n} {(t := R.tune(rows, near=n))} any@1,3,10 {t and R.any_at(rows, t[1])}" for n in (50, 58)), flush=True)

"""hook.py DUMPS BASE MODEL[@ALPHA]...: an extra measurement, not in the rule.
The prompt hook adds a few memories unasked, so what counts there is a right
one among the best three AND the question getting past the threshold. For each
model, the scale that gives most of these at a given silence; reply length
plays no part."""
import sys
import numpy as np
import replay as R
from compare_fns import first, pm
from evaluate import scores

dumps, base, *specs = sys.argv[1:]
rows = R.load(dumps, R.SETS + R.CROSS); P = R.pairs(rows); k = R.kinds(rows)


def best(near, scales=R.SCALES):
    out = None
    for a in scales:
        at = np.array([R.opens_at(r, a) for r in rows])
        b = min(np.sort(at[k == n])[::-1][need - 1] - 1e-4 for n, need in (("offtopic", 44), ("unknown", near), ("cross", 681)))
        v = (first(rows, a, 3) == 1) & (at <= b)
        if out is None or v.sum() > out[0].sum(): out = v.astype(int), a, round(float(b), 2), [int((at[k == n] > b).sum()) for n in ("offtopic", "unknown", "cross")]
    return out


R.attach(rows, scores(dumps, base, base, P))
ref = best(50, [1.0])[0]
for s in [base] + specs:
    R.attach(rows, scores(dumps, base, s, P))
    for near in (50, 58):
        v, a, b, quiet = best(near)
        print(s.split("/")[-1], f"near>={near}: right in the best 3 and shown {int(v.sum())} of 323, silent {quiet}, scale {a}, offset {b}, against shipped {pm(ref, v)}", flush=True)

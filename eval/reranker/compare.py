"""compare.py DUMPS BASE MODEL[@ALPHA]...: each model at its tuned
scale (near-miss silence at least 50, and at least 58) against BASE as shipped:
totals, any@k, and how many questions each gained and lost."""
import sys
import replay as R
from compare_fns import first, pm
from evaluate import scores

dumps, base, *specs = sys.argv[1:]
rows = R.load(dumps, R.SETS + R.CROSS); P = R.pairs(rows); k = R.kinds(rows)
R.attach(rows, scores(dumps, base, base, P))
ref, tops = R.outcomes(rows), {n: first(rows, 1, n) for n in (1, 3, 10)}
print("shipped", R.totals(rows, ref), "any@1,3,10", [int(v.sum()) for v in tops.values()])
for s in specs:
    R.attach(rows, scores(dumps, base, s, P))
    for near in (50, 58):
        for size in (5.6, 99):
            t = R.tune(rows, near=near, size=size)
            if not t: print(s, near, size, "no setting"); continue
            o = R.outcomes(rows, t[1], t[2])
            print(s, f"near>={near} size<={size}", t, "size %.1f" % R.reply_size(rows, *t[1:]), "| delivered", pm(ref, o, k == "ans"), "| near", pm(ref, o, k == "unknown"), "| wrong store", pm(ref, o, k == "cross"),
                  "|", *(f"any@{n} {int((v := first(rows, t[1], n)).sum())} {pm(tops[n], v)}" for n in tops), flush=True)

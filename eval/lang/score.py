"""The verdict on README.md's rule, from run.py's output: python3 score.py OUT.json [--old base --new new]

Counts per family and language, both builds. Paired differences by the exact McNemar test, one-sided; the rate of unrelated prompts at which
the hook speaks against that of English today by Newcombe's interval, one-sided 95%. Stdlib only.
"""
import argparse
import json
from math import comb, sqrt

FAM = {"CJK": ["zh", "ja", "ko"], "Russian": ["ru"], "Latin": ["de", "es", "it", "pt", "fr"]}
Z = 1.6449


def mcnemar(up, down):
    """P of at least `up` of the up + down changed ones going up by chance."""
    n = up + down
    return sum(comb(n, k) for k in range(up, n + 1)) / 2 ** n if n else 1.0


def wilson(k, n):
    p, d = k / n, 1 + Z * Z / n
    m, h = (p + Z * Z / 2 / n) / d, Z * sqrt(p * (1 - p) / n + Z * Z / 4 / n / n) / d
    return m - h, m + h


def above(k1, n1, k2, n2):
    """The difference of two rates and its upper bound (Newcombe)."""
    p, q = k1 / n1, k2 / n2
    return p - q, p - q + sqrt((wilson(k1, n1)[1] - p) ** 2 + (q - wilson(k2, n2)[0]) ** 2)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--old", default="base")
    ap.add_argument("--new", default="new")
    a = ap.parse_args()
    rows = [r for r in json.load(open(a.out, encoding="utf-8")) if r["kind"] != "saved"]

    def hits(b, kind, langs, way="LL"):
        return [bool(r["n"] if kind == "off" else r["in"]) for x in langs for r in rows if (r["bin"], r["kind"], r["lang"], r["way"]) == (b, kind, x, way)]

    def pair(kind, langs, way="LL"):
        o, n = hits(a.old, kind, langs, way), hits(a.new, kind, langs, way)
        assert len(o) == len(n)
        up, down = sum(y and not x for x, y in zip(o, n)), sum(x and not y for x, y in zip(o, n))
        return f"{sum(o)} -> {sum(n)} of {len(n)} (+{up} -{down}, p up {mcnemar(up, down):.4f}, p down {mcnemar(down, up):.4f})"

    eng = hits(a.old, "off", ["en"])
    print(f"English today speaks on {sum(eng)} of {len(eng)} unrelated prompts")
    for name, langs in [*FAM.items(), *((x, [x]) for f in FAM.values() for x in f), ("en", ["en"])]:
        print(f"\n{name}")
        for kind in ("mcp", "cli", "hook-q", "hook-p", "off", "keep", "pass", "dup"):
            if not hits(a.new, kind, langs):
                continue
            print(f"  {kind:7}{pair(kind, langs)}")
        off = hits(a.new, "off", langs)
        d, top = above(sum(off), len(off), sum(eng), len(eng))
        print(f"  off, new, less English today: {100 * d:+.1f} points, at most {100 * top:+.1f}")
        was = hits(a.old, "off", langs)
        d, top = above(sum(off), len(off), sum(was), len(was))
        print(f"  off, new, less the same languages before: {100 * d:+.1f} points, at most {100 * top:+.1f}")
        for b in (a.old, a.new):
            spoke = [r for r in rows if r["bin"] == b and r["way"] == "LL" and r["lang"] in langs and r["kind"] in ("hook-q", "hook-p", "off") and r["n"]]
            print(f"  hook spoke {len(spoke)} times, {sum(bool(r['in']) for r in spoke)} with the right memory ({b})")
        if name != "en":
            for way in ("EL", "LE"):
                if not hits(a.new, "off", langs, way):
                    continue
                print(f"  {way} mcp {pair('mcp', langs, way)}; off {pair('off', langs, way)}")


if __name__ == "__main__":
    main()

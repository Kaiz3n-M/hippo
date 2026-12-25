"""README.md's second rule, points 1 to 6 and the English rows of 7, applied: python3 judge.py OUT.json...   (builds old, a, b in each). Stdlib only."""
import json
import sys

from score import FAM, above, mcnemar

R = [r for f in sys.argv[1:] for r in json.load(open(f, encoding="utf-8")) if r["kind"] != "saved"]


def rows(b, kind, langs, way="LL"):
    return [r for x in langs for r in R if (r["bin"], r["kind"], r["lang"], r["way"]) == (b, kind, x, way)]


def hits(b, kind, langs, way="LL"):
    return [bool(r["n"] if kind == "off" else r["in"]) for r in rows(b, kind, langs, way)]


def pair(b, kind, langs):
    o, n = hits("old", kind, langs), hits(b, kind, langs)
    assert len(o) == len(n) and o
    up, down = sum(y and not x for x, y in zip(o, n)), sum(x and not y for x, y in zip(o, n))
    return sum(o), sum(n), len(n), mcnemar(up, down), mcnemar(down, up)


def told(name, met, *what):
    print(f"  {name:34}{'met' if met else 'MISSED':8}", *what)
    return met


def gain(b, kind, langs, latin, points=0):
    o, n, k, up, down = pair(b, kind, langs)
    met = n - o >= -0.05 * k and down >= 0.05 if latin else up < 0.05 and 100 * (n - o) >= points * k
    return met, f"{o} -> {n} of {k}, p up {up:.4f}, p down {down:.4f}"


def quiet(b, langs):
    n, e = hits(b, "off", langs), hits("old", "off", ["en"])
    d, top = above(sum(n), len(n), sum(e), len(e))
    return top < 0.10, f"{sum(n)} of {len(n)}, English {sum(e)} of {len(e)}: {100 * d:+.1f} points, at most {100 * top:+.1f}"


def noisier(b, lang, way):
    o, n = hits("old", "off", [lang], way), hits(b, "off", [lang], way)
    return 100 * (sum(n) - sum(o)) / len(n), f"{sum(o)} -> {sum(n)} of {len(n)}"


def hook(langs, latin):
    if latin:
        said = {b: [bool(r["in"]) for k in ("hook-q", "hook-p", "off") for r in rows(b, k, langs) if r["n"]] for b in ("old", "a")}
        share = {b: sum(v) / max(1, len(v)) for b, v in said.items()}
        o, n, k, *_ = pair("a", "hook-q", langs)
        three = share["a"] >= 1.3 * share["old"] and 2 * n >= o, f"right when it speaks {share['old']:.3f} -> {share['a']:.3f}; questions {o} -> {n} of {k}"
    else:
        three = gain("a", "hook-q", langs, False)
    return three, quiet("a", langs)


for fam, langs in FAM.items():
    print(fam)
    latin = fam == "Latin"
    m, w = gain("a", "mcp", langs, latin, 8)
    one = told("1 recall", m, w)
    told("  the same in b", [r["got"] for r in rows("a", "mcp", langs)] == [r["got"] for r in rows("b", "mcp", langs)])
    o, n, k, up, _ = pair("a", "keep", langs)
    po, pn, pk, *_ = pair("a", "pass", langs)
    two = told("2 capture", n >= 0.25 * k and up < 0.05 and pn <= 0.1 * pk, f"kept {o} -> {n} of {k}, passing {po} -> {pn} of {pk}")
    three, four = hook(langs, latin)
    o, n, k, *_ = pair("a", "hook-p", langs)
    ok = told("3 hook, questions", *three) & told("4 silence", *four)
    print(f"    requests {o} -> {n} of {k}")
    loud = []
    for x in langs:
        (d, w), (e, v) = noisier("a", x, "LL"), noisier("a", x, "EL")
        if not told(f"5 {x}", d <= 5 and e <= 5, f"{w} ({d:+.1f}); over English notes {v} ({e:+.1f})"):
            loud.append(x)
    old = {}
    for x in langs:
        (d, w), (e, v) = noisier("b", x, "LL"), noisier("b", x, "EL")
        old[x] = told(f"6 {x}", d <= 5 and e <= 10, f"{w} ({d:+.1f}); over English notes {v} ({e:+.1f})")
    six = told("6 old hook, questions", *gain("b", "hook-q", langs, True))
    left = [x for x in langs if x not in loud]
    if ok and loud and left:
        three, four = hook(left, latin)
        ok = told("3 without " + ",".join(loud), *three) & told("4 without " + ",".join(loud), *four)
    new = left if ok else []
    rest = [x for x in langs if x not in new]
    if not one:
        out = "nothing"
    else:
        out = ("recall and capture" if two else "recall") + "; new hook: " + (",".join(new) or "none") + "; old hook: " + (",".join(x for x in rest if six and old[x]) or "none")
        out += "; nothing: " + (",".join(x for x in rest if not (six and old[x])) or "none")
    print("  SHIPS", out)
strip = lambda b: [{k: v for k, v in r.items() if k not in ("bin", "ms")} for r in R if r["bin"] == b and r["lang"] == "en"]  # noqa: E731
print("English rows the same:", len(strip("old")), strip("old") == strip("a"), strip("old") == strip("b"))

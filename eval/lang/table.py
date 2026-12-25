"""Counts of run.py's rows: python3 table.py OUT.json [--way LL]"""
import collections
import json
import sys

rows = json.load(open(sys.argv[1], encoding="utf-8"))
bins = list(dict.fromkeys(r["bin"] for r in rows))
langs = list(dict.fromkeys(r["lang"] for r in rows if r.get("way")))
langs = [x for x in ("en", "zh", "ja", "ko", "de", "es", "it", "pt", "fr", "ru") if x in langs]
for way in ("LL", "EL", "LE"):
    c = collections.defaultdict(lambda: [0, 0, 0])
    for r in rows:
        if r.get("way") == way:
            x = c[r["kind"], r["bin"], r["lang"]]
            hit = r["n"] > 0 if r["kind"] == "off" else r["in"]
            x[0] += hit
            x[1] += bool(r.get("first"))
            x[2] += 1
    if not c:
        continue
    print(f"\n{way}: hits (first) of n; off = something shown, dup = known as a duplicate, keep/pass = taken")
    print("| | |" + "|".join(langs) + "|\n|---|---|" + "---:|" * len(langs))
    for kind in dict.fromkeys(k[0] for k in c):
        for b in bins:
            cells = []
            for l in langs:
                h, f, n = c[kind, b, l]
                cells.append("" if not n else f"{h}/{n}" + (f" ({f})" if kind in ("cli", "mcp", "hook-q", "hook-p") else ""))
            print(f"|{kind}|{b}|" + "|".join(cells) + "|")

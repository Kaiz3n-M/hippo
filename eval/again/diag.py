"""Not part of the plan; development only, looked at after the result.  python3 diag.py OUT_FOLDER
What would it cost to find half of the development pairs? And how far does the filter alone let the detector get?"""
import json, sys
from common import candidate
from pairs import SAME

print("filter passes both wordings:", sum(candidate(a) and candidate(b) for a, b in SAME), "of", len(SAME))
data = json.load(open(sys.argv[1] + "/dev.json"))
for f, d in data.items():
    for s in ("potion", "rerank", "fused", "gte"):
        sc = lambda r: r["best"].get(s, (-1e9, ""))[0]
        own = sorted((sc(r) for r in d["pairs"] if r["group"] == "same" and r["best"].get(s, ("", ""))[1] == r["first"]), reverse=True)
        nearest_is_own = len(own)
        if len(own) < 15:
            print(f"filter={f} {s}: own first message is the nearest for only {len(own)} of 30")
            continue
        t = own[14]
        near = sum(sc(r) >= t for r in d["pairs"] if r["group"] != "same")
        ords = sum(sc(r) >= t for r in d["ord"])
        print(f"filter={f} {s}: 15 of 30 found at {t:.3f}; near {near} of 30, ordinary {ords} of {len(d['ord'])}; own nearest for {nearest_is_own}")

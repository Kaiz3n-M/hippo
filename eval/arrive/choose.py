"""Choose a way of phrases.py on one half of the projects, count it on the other; wide replies only.   choose.py KEEP"""
import sys
from collections import defaultdict

from phrases import count, half, kin, load, ways

SIZES = (700, 2000, 5000, 10000)
got = defaultdict(dict)
for size in SIZES:
    z = load(size)
    conv = kin(z["mem"])
    for w, f in ways().items():
        for talk in (None, conv):
            for h in (0, 1):
                got[w + (" + talk" if talk else "")][size, h] = count([x for x in z["rows"] if half(x["project"]) == h], z["mem"], f, True, talk)
            if size == 5000:
                got[w + (" + talk" if talk else "")]["real"] = count([x for x in z["rows"] if x["from"] == "scale"], z["mem"], f, True, talk)
share = lambda w, h: sum(got[w][s, h]["all"] / got[w][s, h]["n"] for s in SIZES) / len(SIZES)  # noqa: E731
show = lambda w, h: "  ".join(f"{s}: {got[w][s, h]['all']}/{got[w][s, h]['n']} -{got[w][s, h]['lost']} +{got[w][s, h]['won']}" for s in SIZES)  # noqa: E731
for plain in (True, False):
    names = [w for w in got if not (plain and w.endswith("talk"))]
    for h in (0, 1):
        best = sorted(names, key=lambda w: -share(w, h))
        print(f"\n{'without' if plain else 'with'} the conversation's own; the best on half {h}: {[(w, round(share(w, h), 3)) for w in best[:4]]}")
        for w in ("today", best[0]):
            print(f"  {w:42} half {h}: {show(w, h)}\n  {'':42} half {1 - h}: {show(w, 1 - h)}")
print("\nthe 20 sessions of eval/scale itself, 5,000 notes")
for w in ("today", "today + talk", "mean; first 3 stay", "best wording; first 3 stay", "in turn; first 3 stay", "fusion, 10; first 3 stay", "the same; first 3 stay, 10", "the same; first 3 stay, 10 + talk", "in turn; first 3 stay + talk"):
    r = got[w]["real"]
    print(f"  {w:42} parts {r['view']}/{r['parts']}  all {r['all']}/{r['n']}  -{r['lost']} +{r['won']}  chars {r['chars'] / r['calls']:.0f}")

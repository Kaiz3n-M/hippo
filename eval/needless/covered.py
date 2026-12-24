"""python3 covered.py RUN.json JUDGED.json : could `remember` tell without a model that the project says it already? For each saved memory the
largest share of its content words (first six letters) found in three neighbouring lines of the documents, or of any file."""
import json, re, sys
runs = {(r["arm"], r["name"], r["rep"]): r for r in json.load(open(sys.argv[1]))}
STOP = set("the a an is are was were be to of in on for and or not with that this it its as at by from so when but user wants project must never always any every has have had they their because than".split())
words = lambda s: {x[:6] for x in re.findall(r"[a-z0-9]{3,}", s.lower()) if x not in STOP}
X = []
for o in json.load(open(sys.argv[2])):
    files = runs[o["arm"], o["name"], o["rep"]]["files"]
    win = [(k.endswith(".md"), words(" ".join(v.split("\n")[i:i + 3]))) for k, v in files.items() for i in range(len(v.split("\n")))]
    for s in o["saves"]:
        q = words(s["text"]); X.append((s["lab"], *(max((len(q & w) / max(1, len(q)) for d, w in win if d or not docs), default=0) for docs in (True, False)), s["text"]))
for z in range(len(X[0][0])):
    good, bad = [x for x in X if x[0][z] in "LK"], [x for x in X if x[0][z] in "DSMX"]
    for c, name in ((1, "documents"), (2, "all files")):
        auc = sum((b[c] > g[c]) + (b[c] == g[c]) / 2 for b in bad for g in good) / max(1, len(good) * len(bad))
        cut = [f"{t}: {sum(b[c] >= t for b in bad)} needless, {sum(g[c] >= t for g in good)} useful" for t in (.3, .4, .5, .6)]
        print("judge", z + 1, name, f"AUC {auc:.2f} of {len(bad)} needless and {len(good)} useful | caught at", "; ".join(cut))

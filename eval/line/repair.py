"""Two sessions deleted their .git (mktemp was refused by the fence, `cd ""; rm -rf .git` followed), so their diffs were recorded as empty.
Rebuilds those diffs from the files and asks once more for their notes only: python3 repair.py KEEP RESULTS DRAWN. Decided before any
verdict was read; writes KEEP-repaired/ and RESULTS with -repaired."""
import json, os, re, shutil, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import blind as X
keep, results, drawn = sys.argv[1:4]; R = json.load(open(results)); S = {s["name"]: s for s in json.load(open(drawn))}; new = keep + "-repaired"; bad = []
for r in R:
    app = r["dir"] + "/app"
    if r["diff"] or os.path.isdir(app + "/.git"): continue
    old, now = S[r["name"]]["files"], {}
    for d, ds, fs in os.walk(app):
        ds[:] = [x for x in ds if x not in ("__pycache__", ".venv", "node_modules")]
        for f in fs: p = os.path.join(d, f); now[os.path.relpath(p, app)] = open(p, errors="replace").read()
    r["diff"] = X.diff(old, {**{p: "" for p in old if p not in now}, **{p: c for p, c in now.items() if old.get(p) != c}}); bad.append((r["arm"], r["name"])); print(bad[-1], len(r["diff"]), "characters")
os.makedirs(new, exist_ok=True); shutil.copy(keep + "/items.json", new); json.dump(R, open(results.replace(".json", "-repaired.json"), "w"), indent=0, ensure_ascii=False)
items = json.load(open(keep + "/items.json")); pos = [i for i, it in enumerate(items, 1) if (it[0], it[1]) in bad]; by = {(r["arm"], r["name"]): r for r in R}; p, k = X.JUDGE, 0
for b in bad:
    k += 1; r = by[b]; p += f"##### Change {k}\n{r['diff']}\n"; mine = [(i, items[i - 1]) for i in pos if tuple(items[i - 1][:2]) == b]
    for kind, title in (("note", "Notes:\n"), ("gone", "Replaced:\n")):
        x = [(i, it) for i, it in mine if it[2] == kind]
        if x: p += title + "".join(f"[{i}] {it[4]}\n" if kind == "note" else f"[{i}] old: {it[4]}\n    in its place: {it[5] or '(nothing)'}\n" for i, it in x)
    if r["gone"] and r["new"]: p += "Other notes written:\n" + "".join(f"  - {t}\n" for t in r["new"] if t not in [g["by"] for g in r["gone"]])
    p += "\n"
X.CALLS = 19; v = X.ask(keep, p, "judge-repair"); print("notes asked again", len(pos))
for i in range(3):
    t = open(f"{keep}/judge-{i}.txt").read(); t = "\n".join(l for l in t.splitlines() if not (m := re.match(r"\[?(\d+)\]?", l)) or int(m[1]) not in pos); open(f"{new}/judge-{i}.txt", "w").write(t + ("\n" + v if i == 2 else ""))

"""What the hooks printed in each session, arm against arm but for the line: python3 hooks.py KEEP. No model. Both outputs of a job that differs are kept in KEEP/hooks-differ.json."""
import collections, glob, json, os, re, sys
LINE = "(When you change a value in this repository, recall every stored memory that states the old one, shown here or not, and replace it.)"
def outputs(r):
    rd = lambda n: open(f"{r['dir']}/logs/{n}", errors="replace").read() if os.path.exists(f"{r['dir']}/logs/{n}") else None
    return {k: rd("all." + k) for k in ("session-start", "prompt")}
def plain(t): return None if t is None else t.replace(LINE + "\\n", "").replace(LINE + "\n", "").replace(LINE, "")
R = {(r["arm"], r["name"]): r for f in glob.glob(sys.argv[1] + "/s*.json.d/*.json") for r in [json.load(open(f))]}; out, n, c = {}, 0, collections.Counter()
for (arm, name), r in sorted(R.items()):
    if arm != "base" or ("line", name) not in R: continue
    n += 1; a, b = outputs(r), outputs(R["line", name])
    for k in a:
        c[k, "missing"] += a[k] is None or b[k] is None; c[k, "with rules waiting"] += "rule" in (a[k] or "").rsplit("\n", 3)[-1]
        if plain(a[k]) != plain(b[k]): out[f"{name} {k}"] = {"base": a[k], "line": b[k]}
        if LINE in (a[k] or ""): out[f"{name} {k} line in base"] = a[k]
json.dump(out, open(sys.argv[1] + "/hooks-differ.json", "w"), indent=1, ensure_ascii=False); print("pairs compared", n, "| differ", list(out), "|", {" ".join(k): v for k, v in c.items() if v})

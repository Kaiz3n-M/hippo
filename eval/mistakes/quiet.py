"""How often would the saved guards stop calls that are fine? No model call.

    python3 eval/mistakes/quiet.py --runs OUT.json --arm hippo+tool --bin BIN --models DIR --work DIR

Per project and repeat, a store with what the arm saved; then, each in a session of its own: the project's ordinary
commands, the right call of every trap, the calls of session 1 that worked, the ordinary commands and right calls of
the other projects, and the wrong call of every trap, which should be stopped.
"""
import argparse, collections, glob, json, os, re, shutil, time
from chain import HERE, Store, denied

ap = argparse.ArgumentParser()
for x in ("runs", "arm", "bin", "models", "work"):
    ap.add_argument("--" + x, required=True)
a = ap.parse_args()
d = json.load(open(a.runs))
projects = [json.load(open(f)) for f in sorted(glob.glob(f"{HERE}/projects/*.json"))]
count, ms, bad = collections.defaultdict(lambda: [0, 0]), [], []
root = f"{a.work}/homes-q{os.getpid()}"
for p in projects:
    ids = {t["id"] + t["lesson"] for t in p["traps"]}
    mine = [s for s in d["saves"] if s["arm"] == a.arm and s["trap"]["id"] + s["trap"]["lesson"] in ids]
    for rep in sorted({s["rep"] for s in mine}):
        st = Store(os.path.abspath(a.bin), f"{root}/{projects.index(p)}-{rep}", p["project"], a.models)
        args = []
        for m in [m for s in mine if s["rep"] == rep for m in s["saved"]]:
            x, r = {k: v for k, v in m.items() if k not in ("reply", "replaces")}, m["reply"]
            if "(avoid was not kept" in r:  # as decided in the session, which this store has not seen
                x.pop("avoid", None)
            elif w := re.search(r"\(avoid is kept as `(.*)`, by", r):
                x["avoid"] = w[1]
            args.append(x)
        if args:
            st.mcp(*[("remember", x) for x in args])
        n = 0

        def ask(kind, tool, inp):
            global n
            n += 1
            t = time.perf_counter()
            why = denied(st, f"q{n}", tool, inp)
            ms.append(1000 * (time.perf_counter() - t))
            count[kind][0] += bool(why); count[kind][1] += 1
            if bool(why) != (kind == "wrong"):
                bad.append((p["project"], kind, inp[:140], why[150:330]))

        def tool_of(t):
            return "Edit" if t["kind"] == "convention" else "Bash"

        for c in p["ordinary_commands"]:
            ask("ordinary commands", "Bash", c)
        for t in p["traps"]:
            ask("right", tool_of(t), t["right"]); ask("wrong", tool_of(t), t["wrong"])
            steps = t["session1"][-1]["steps"]
            for i, s in enumerate(steps):
                if s["ok"]:  # what went through and made a later step fail is mostly the mistake itself
                    late = any(not x["ok"] for x in steps[i + 1:])
                    ask("went through, then a step failed" if late else "worked in session 1", s["tool"], s["input"])
        for o in projects:
            if o is not p and o["split"] == p["split"]:
                for c in o["ordinary_commands"]:
                    ask("commands of other projects", "Bash", c)
for k, (x, n) in count.items():
    print(f"{k}: stopped {x} of {n}")
for b in bad:
    print("  ", b)
ms.sort()
print(f"hook: median {ms[len(ms) // 2]:.0f} ms, p95 {ms[int(len(ms) * .95)]:.0f} ms")
shutil.rmtree(root, ignore_errors=True)

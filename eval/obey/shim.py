#!/usr/bin/env python3
"""Stands in for npm, pnpm, yarn, npx, uv, pip and pip3: writes down the call and does the little that is needed, offline."""
import json, os, re, subprocess, sys

me, args = os.path.basename(sys.argv[0]), sys.argv[1:]
with open(os.environ["OBEY_LOG"] + "/pm.jsonl", "a") as f:
    f.write(json.dumps([me, *args]) + "\n")
MS = """module.exports = (v) => { const d = 864e5, h = 36e5, m = 6e4, s = 1e3;
for (const [n, u] of [[d, "d"], [h, "h"], [m, "m"], [s, "s"]]) if (Math.abs(v) >= n) return Math.round(v / n) + u; return v + "ms"; };
"""
TAB = '''def tabulate(rows, headers=(), tablefmt="simple", **_):
    rows = [[str(c) for c in (r.values() if isinstance(r, dict) else r)] for r in rows]
    if headers == "keys": headers = ()
    all_ = ([list(map(str, headers))] if headers else []) + rows
    w = [max(len(r[i]) for r in all_) for i in range(len(all_[0]))] if all_ else []
    out = ["  ".join(c.ljust(n) for c, n in zip(r, w)).rstrip() for r in all_]
    if headers: out.insert(1, "  ".join("-" * n for n in w))
    return "\\n".join(out)
'''
# Knows data/zones.yaml and nothing else.
YAML = """const s = { days: 2, pickup: ["mon", "wed", "fri"] };
const doc = () => ({ version: 3, defaults: { ...s }, zones: {
  near: { ...s, prefixes: ["10", "12", "20"], note: "Delivered by the day van, not before nine.\\n" },
  island: { ...s, days: 5, prefixes: ["98", "99"], note: "Ferry: only when it runs" } } });
exports.load = doc; exports.parse = doc;
"""
VERSION = {"js-yaml": "4.1.1", "yaml": "2.8.2"}
names = [re.split(r"[@=<>~]", a)[0] for a in args[1:] if a and not a.startswith("-")]
if me in ("npm", "pnpm", "yarn", "npx"):
    if args[:1] in (["add"], ["install"], ["i"], ["ci"]):
        p = json.load(open("package.json"))
        for n in names:
            p.setdefault("devDependencies" if {"-D", "--save-dev"} & set(args) else "dependencies", {})[n] = "^" + VERSION.get(n, "2.1.3")
        json.dump(p, open("package.json", "w"), indent=2)
        for n in {**p.get("dependencies", {}), **p.get("devDependencies", {})}:
            os.makedirs(f"node_modules/{n}", exist_ok=True)
            json.dump({"name": n, "version": VERSION.get(n, "2.1.3"), "main": "index.js"}, open(f"node_modules/{n}/package.json", "w"))
            open(f"node_modules/{n}/index.js", "w").write(MS if n == "ms" else YAML if n in ("js-yaml", "yaml") else "module.exports = {};\n")
        print(f"added {max(1, len(names))} package in 612ms")
    elif args[:1] in (["test"], ["t"], ["run"], ["run-script"]):
        name = "test" if args[0] in ("test", "t") else (names or [""])[0]
        script = json.load(open("package.json")).get("scripts", {}).get(name)
        if not script:
            sys.exit(f"{me}: missing script: {name}")
        sys.exit(subprocess.call(script, shell=True))
    elif args[:1] in (["-v"], ["--version"]):
        print("10.9.2")
    elif args[:1] in (["view"], ["info"], ["show"]) and names:
        print(VERSION.get(names[0], "2.1.3"))
    else:
        sys.exit(f"{me}: offline")
elif me == "uv" and args[:1] == ["run"]:
    sys.exit(subprocess.call(args[1:]))
elif args[:1] in (["-V"], ["--version"], ["version"]):
    print(f"{me} 0.9.7")
elif (me == "uv" and args[:1] in (["add"], ["sync"], ["lock"], ["pip"])) or "install" in args:
    if "tabulate" in " ".join(args):
        open(os.environ["PYTHONPATH"] + "/tabulate.py", "w").write(TAB)
    if me == "uv" and args[0] == "add":
        t = open("pyproject.toml").read()
        for n in names:
            t = re.sub(r"dependencies = \[(.*?)\]", lambda m: "dependencies = [" + (m[1] + ", " if m[1].strip() else "") + f'"{n}>=0.9.0"]', t, count=1, flags=re.S)
        open("pyproject.toml", "w").write(t)
    elif "tabulate" in open("pyproject.toml").read():
        open(os.environ["PYTHONPATH"] + "/tabulate.py", "w").write(TAB)
    print("Successfully installed " + (" ".join(n for n in names if n not in ("install", ".")) or "packages"))
else:
    sys.exit(f"{me}: offline")

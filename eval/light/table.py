"""Differences between arms with ranges (95%, bootstrap over projects, 10,000 draws, seed 1).   table.py RESULTS.json REFERENCE ARM..."""
import json, random, sys

R = json.load(open(sys.argv[1], encoding="utf-8"))
ref, *arms = sys.argv[2:]
X = {(r["arm"], r["name"]): r for r in R}
names = sorted({r["name"] for r in R})
stored = lambda r: sum(f["stored"] for f in r["facts"])  # noqa: E731
second = lambda r: r["again"][0]["stored"].count("yes")  # noqa: E731
met = lambda r: sum(f["stored"] for f in r["facts"] if f["kind"] in ("file", "log"))  # noqa: E731
n_met = lambda r: sum(f["kind"] in ("file", "log") for f in r["facts"])  # noqa: E731
double = lambda r: sum(x > 0 for x in r["repeats"])  # noqa: E731
double2 = lambda r: sum(x > 0 for x in r["again"][0]["repeats"])  # noqa: E731
size, facts, one = lambda r: len(r["kinds"]), lambda r: len(r["facts"]), lambda r: 1  # noqa: E731
ROWS = [("facts stored, %", stored, facts, 100), ("  second reading", second, facts, 100), ("  met in files and logs, %", met, n_met, 100), ("double notes, %", double, size, 100), ("  second reading", double2, size, 100),
        ("work, $ a project", lambda r: r["work"], one, 1), ("work and reading, $", lambda r: r["work"] + r["read"], one, 1), ("steps", lambda r: r["steps"], one, 1)]
for label, f, g, k in ROWS:
    val = lambda a, ns: k * sum(f(X[a, n]) for n in ns) / max(1e-9, sum(g(X[a, n]) for n in ns))  # noqa: E731, B023
    out = [f"{ref} {val(ref, names):.4g}"]
    for a in arms:
        rnd, d = random.Random(1), []
        for _ in range(10000):
            ns = rnd.choices(names, k=len(names))
            d.append(val(a, ns) - val(ref, ns))
        d.sort()
        out.append(f"{a} {val(a, names):.4g} ({d[250]:+.4g} to {d[9749]:+.4g})")
    print(f"{label:28}", " | ".join(out))

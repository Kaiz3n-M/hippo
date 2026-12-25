"""python3 score.py CASES RUN.json WORK [-v] : completeness and length of the lists run.py took. The interval of the pieces is over subjects (bootstrap),
as the pieces of one subject hang together; that of the subjects is Wilson's."""
import json, os, random, re, sqlite3, sys
R = json.load(open(sys.argv[2])); v = "-v" in sys.argv
C = {s["name"]: s for s in json.load(open(sys.argv[1]))}
def wilson(k, n, z=1.96): p = k / n; d = 1 + z * z / n; c = p + z * z / 2 / n; h = z * (p * (1 - p) / n + z * z / 4 / n / n) ** .5; return (c - h) / d, (c + h) / d
def boot(x, m=20000):
    r = random.Random(7); s = sorted(sum(a for a, _ in y) / sum(b for _, b in y) for y in ([x[r.randrange(len(x))] for _ in x] for _ in range(m))); return s[int(.025 * m)], s[int(.975 * m)]
def part(t):
    """Which part of the printed list each number is in."""
    out, k = {}, None
    for l in t.split("\n"):
        if l.startswith("These"): k = l.split()[1] + " " + l.split()[2]
        elif m := re.match(r"  #(\d+) ", l): out[int(m[1])] = k
    return out
def mid(x): x = sorted(x); return x[len(x) // 2]
if __name__ == "__main__":
    for big in (None, False, True):
        S = [r for r in R if big is None or r["big"] == big]
        if not S: continue
        print(f"\n{'All' if big is None else 'About 1,000' if big else 'About 340'}: {len(S)} subjects, {mid([r['live'] for r in S])} memories\n\n| list | pieces | 95% | whole subjects | 95% | read, median | worst |\n|---|---:|---|---:|---|---:|---:|")
        for k in ["new", *(k for k in S[0]["lists"] if k != "new")]:
            top = lambda r: set(r["lists"][k]) & set(r["want"]); x = [(len(top(r)), len(r["want"])) for r in S]; a, b = map(sum, zip(*x)); w = sum(p == q for p, q in x); lo, hi = boot(x); wl, wh = wilson(w, len(x))
            n = [len(r["lists"][k]) for r in S]; print(f"| {k} | {a} of {b} ({a / b:.1%}) | {lo:.1%} to {hi:.1%} | {w} of {len(x)} | {wl:.0%} to {wh:.0%} | {mid(n)} | {max(n)} |")
        cut = [len(r["all"]) for r in S]; print("cut off:", sum(c > len(r["lists"]["new"]) for c, r in zip(cut, S)), "| longest without a limit:", max(cut), "| seconds, median and worst:", mid([r["seconds"] for r in S]), max(r["seconds"] for r in S))
        where = {}; size = {}
        for r in S:
            p = part(r["text"])
            for i in r["all"]: size[p[i]] = size.get(p[i], 0) + 1
            for i in r["want"]: where[p.get(i)] = where.get(p.get(i), 0) + 1
        print("where the pieces are:", where, "| how long the parts are:", size)
    if v:
        for r in R:
            by = dict(sqlite3.connect(os.path.join(sys.argv[3], "store", r["name"], "memory.db")).execute("select id, text from memories")); p = part(r["text"])
            for i in r["want"]:
                if i not in r["lists"]["new"]: print(r["name"], "|", C[r["name"]]["typed"], "| MISSED" if i not in r["all"] else "| CUT", i, by[i])
                elif p[i] and "only" in p[i] or p[i] == "These are": print(r["name"], "|", C[r["name"]]["typed"], "| only alike,", r["lists"]["new"].index(i) + 1, by[i])

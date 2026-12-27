"""The recorded replacements of eval/rewrite: python3 recorded.py code|plan|judge|count KEEP [RUN CAP] [N]. A draw of N by a seed is judged; `code` shows what the code settles on the others."""
import json, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); import measure as M, plant as P
def cases():
    R = json.load(open(HERE + "/../rewrite/dev/result.json")); L = {(n[0], P.note(n)): n for n in M.labels(HERE + "/labels-dev.txt")}; out = []
    for r in R:
        for g in r["gone"]:
            n = L.get((r["name"], g["text"]))
            if n and g["by"]: out.append((r["arm"], n, g["by"], [t for t in r["new"] if t != g["by"]]))
    random.Random(5).shuffle(out); return out
def questions(m, C):
    out = []
    for i, (arm, n, by, new) in enumerate(C):
        d = P.D[n[0]]; note = P.note(n); near = [note] + [x[3] for x in n[2] if x[3]] + M.clauses(note) + re.split(r"(?<=[.!?])\s+", d["task"])
        src = M.sources(d["task"], [c["note"] for c in d["changes"]], M.whole(d["files"], d["changes"][0]["lines"]))
        out += [((i, arm, n[0], note, by), k, q) for k, q in M.items(m, note, n[2], "\n".join([by] + new), near, src, by)]
    return out
if __name__ == "__main__":
    step, keep = sys.argv[1:3]; C = cases(); N = 15
    if step == "code":
        Q = questions(M.Measure(keep, 0), C[N:]); print(len(C), "recorded;", len(Q), "questions on those not drawn, by code", sum(q[0] is not None for *_, q in Q))
        for w, k, q in Q:
            if q[0] is not None and (k[0] == "unknown" or M.fault(k[0], q[0]) or k[0] == "clause" and not k[1] in w[3]): print(M.fault(k[0], q[0]) or ("+" if q[0] else "-"), "|", k[0], "|", k[1], "| NEW:", w[4][:260])
    if step in ("plan", "judge"):
        run, cap = int(sys.argv[3]), int(sys.argv[4]); m = M.Measure(keep, cap, run); Q = questions(m, C[:N]); print("questions", len(Q), "for the model", len({q[1] for *_, q in Q if q[0] is None}))
        if step == "judge": A = m.settle([q for *_, q in Q]); json.dump([[w, k, a, by] for (w, k, _), (a, by) in zip(Q, A)], open(f"{keep}/recorded-{run}.json", "w"), ensure_ascii=False, indent=0)

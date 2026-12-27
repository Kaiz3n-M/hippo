"""python3 fair.py FOLDERS.json WORK MODELS HIPPO [--only N,N] [--check] [--table] : what following costs against a store that is equally right. Two arms, one program:
`follow` (spring, hippo follow on, autumn) and `fresh` (the autumn folder imported into an empty store). --check: do both stores say the same? No sessions. Otherwise real Claude Code as in
agents.py, three questions a session; the two arms of a folder and agent start together. Even folders with Haiku 5.5, odd ones with Sonnet 5.6."""
import argparse, concurrent.futures as cf, json, os, random, statistics as st, threading, time
import agents as A, live as L, replay as R
ap = argparse.ArgumentParser(); [ap.add_argument(x) for x in ("folders", "work", "models", "hippo")]; ap.add_argument("--only"); ap.add_argument("--check", action="store_true"); ap.add_argument("--table", action="store_true")
ARMS = ("follow", "fresh")
def says(b): t = time.time(); return sorted(x for _, x, s, e in b.rows() if s is None and (e is None or e > t))
def check(a, i, d):
    S = []
    for arm in ARMS: b = R.Box(f"{a.work}/c/{i}.{arm}", d, a.models, a.hippo); R.season(b, d, arm); S.append(says(b))
    print(i, d["project"], "same" if S[0] == S[1] else "DIFFERENT " + json.dumps([[x for x in S[0] if x not in S[1]], [x for x in S[1] if x not in S[0]]], ensure_ascii=False), len(S[0]), flush=True); return S[0] == S[1]
def one(a, i, d, arm, agent, gate):
    f = f"{a.work}/{i}.{arm}.{agent}.json"
    if os.path.exists(f): return json.load(open(f))
    u = A.Place(a, "u" + format(i * 4 + 2 * (arm == "follow") + (agent == "claude"), "02d"), d, arm, agent, L.MODELS[i % 2]); c = [n for n in d["notes"] if n["kind"] == "changed"]; g = [n for n in d["notes"] if n["kind"] == "deleted"]
    try:
        if gate: gate.wait(120)
        s = u.talk(0, [c[0]["question"], g[0]["question"], c[1]["question"]], auto=u.auto)
    finally: u.clean()
    with L.LOCK: open(a.work + "/sessions.jsonl", "a").write(json.dumps({"at": time.strftime("%F %T"), "i": i, "arm": arm, "agent": agent, "usd": s["usd"], "wall": s["wall"], "error": s["error"]}) + "\n")
    print(i, arm, agent, u.model, f"error={s['error']}", flush=True)
    if s["error"]: return None
    say = lambda t, n: "new" if R.has(t, n["now"]) else "old" if R.has(t, n["old"]) else "none"
    s |= {"i": i, "arm": arm, "agent": agent, "model": u.model, "said": [say(s["replies"][0], c[0]), say(s["replies"][1], g[0]), say(s["replies"][2], c[1])]}; json.dump(s, open(f, "w"), ensure_ascii=False, indent=1); return s
def table(S):
    S = {(s["i"], s["agent"], s["arm"]): s for s in S}; print("| agent | arm | sessions | changed: new | old | neither | deleted: value told | mean $ | mean seconds | tool calls | requests |\n|" + "---|" * 11)
    for g in ("other", "claude"):
        N = sorted(i for i, a, m in S if a == g and m == "fresh" and (i, g, "follow") in S)
        if not N: continue
        for m in ARMS:
            x = [S[i, g, m] for i in N]; ch = [v for s in x for v in (s["said"][0], s["said"][2])]; mean = lambda f: st.mean(map(f, x))
            print(f"| {g} | {m} | {len(x)} | {ch.count('new')} | {ch.count('old')} | {ch.count('none')} | {sum(s['said'][1] == 'old' for s in x)} | {mean(lambda s: s['usd']):.4f} | {mean(lambda s: s['wall']):.2f} | {mean(lambda s: len(s['calls'])):.2f} | {mean(lambda s: s['requests']):.2f} |")
        for k in ("usd", "wall"):
            r = lambda n: sum(S[i, g, "follow"][k] for i in n) / sum(S[i, g, "fresh"][k] for i in n) - 1; q = random.Random(1); parts = [[i for i in N if i % 2 == m] for m in (0, 1)]
            B = sorted(r([i for p in parts for i in q.choices(p, k=len(p))]) for _ in range(5000)) if all(parts) else [0] * 5000
            print(f"  {g} {k}: follow against fresh {r(N):+.1%} (95% interval {B[125]:+.1%} to {B[4874]:+.1%})" + "".join(f", {n} {r(p):+.1%}" for n, p in zip(("Haiku", "Sonnet"), parts) if p) + (" BAR +10%: " + ("met" if r(N) <= .10 else "MISSED")))
if __name__ == "__main__":
    a = ap.parse_args(); a.old = a.new = a.hippo; os.makedirs(a.work, exist_ok=True); D = json.load(open(a.folders)); N = [int(x) for x in a.only.split(",")] if a.only else range(len(D))
    if a.check: print(sum(check(a, i, D[i]) for i in N), "of", len(N), "say the same"); raise SystemExit
    if a.table: table([json.load(open(f)) for i in N for g in ("other", "claude") for m in ARMS if os.path.exists(f := f"{a.work}/{i}.{m}.{g}.json")]); raise SystemExit
    with cf.ThreadPoolExecutor(2) as ex:
        for i in N:
            for g in ("other", "claude"):
                order = ARMS if i // 2 % 2 else ARMS[::-1]; gate = None if any(os.path.exists(f"{a.work}/{i}.{m}.{g}.json") for m in ARMS) else threading.Barrier(2)
                if None in list(ex.map(lambda m: one(a, i, D[i], m, g, gate), order)): raise SystemExit("stopped at an error")

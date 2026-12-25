"""python3 heard.py SAY.json WORK HIPPO [OLD ROUNDS] : which messages of say.py the prompt hook takes for a request, without models. To forget: the line it adds. Not to keep: what the session's
file held of the message before is gone. With OLD: the time of both builds' hooks on the ordinary messages, interleaved."""
import json, os, random, shutil, statistics, subprocess, sys, time
say, work, b, *old = sys.argv[1:]; d = json.load(open(say)); u = os.path.realpath(work); shutil.rmtree(u, ignore_errors=True); os.makedirs(u + "/app"); b = os.path.realpath(b)
def hook(b, home, sid, text):
    e = {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": home, "HIPPO_NO_MODEL": "1"}; i = json.dumps(dict(session_id=sid, cwd=u + "/app", prompt=text)); t = time.perf_counter()
    p = subprocess.run([b, "hook", "prompt"], input=i, text=True, capture_output=True, env=e, cwd=u + "/app"); assert not p.returncode, p.stderr; return p.stdout, (time.perf_counter() - t) * 1000
def signals(sid): return json.load(open(f"{u}/home/sessions/{sid}.json")).get("signals") or []
for kind, M in d.items():
    F, O = [], []
    for i, m in enumerate(M):
        sid = f"{kind}{i}"; hook(b, u + "/home", sid, "no, that's wrong, look at the second file again"); assert signals(sid); out, _ = hook(b, u + "/home", sid, m); F.append("deletes nothing" in out); O.append(not F[-1] and not signals(sid))
    print(f"{kind}: {len(M)}, to forget {sum(F)}, not to keep {sum(O)}")
    want = {"forget": F, "dont": [a or b for a, b in zip(F, O)], "back": [a or b for a, b in zip(F, O)]}.get(kind)
    for m, f, o, w in zip(M, F, O, want or [None] * len(M)):
        if w is False or want is None and (f or o): print("   ", "missed" if w is False else "forget" if f else "not to keep", "|", m)
if old:
    T = [[], []]; M = d["work"] + d["code"]; B = [os.path.realpath(old[0]), b]
    for r in range(int(old[1])):
        for n in random.sample((0, 1), 2): T[n].append(hook(B[n], f"{u}/h{n}", "t", M[r % len(M)])[1])
    print("prompt hook, no models: median %.1f ms, %.1f ms; median of the paired differences %+.1f ms" % (*map(statistics.median, T), statistics.median(y - x for x, y in zip(*T))))

"""python3 speed.py WORK MODELS A=binary B=binary : `remember` through the server with the running session's transcript at 0.1, 1 and 8 MB, and the prompt hook over
a store of 40 memories (in B's, 10 of them marked), with the real models; builds in turn, medians."""
import json, os, random, shutil, statistics as st, subprocess, sys, time
work, models = sys.argv[1:3]; B = dict(x.split("=", 1) for x in sys.argv[3:]); shutil.rmtree(work, ignore_errors=True); random.seed(4)
W = [("%s%s" % (a, b)) for a in "ba ko mi ru te sa lo ne pi du".split() for b in "ran tel mos vik dar lun gar pes nor tim".split()]
line = lambda n: " ".join(random.choice(W) for _ in range(n)); E = {}; P = {}; I = {a: 1 for a in B}
def rpc(a, m, i=None, **k):
    p = P[a]; p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": m, "params": k, **({"id": i} if i is not None else {})}) + "\n"); p.stdin.flush()
    while i is not None:
        x = json.loads(p.stdout.readline())
        if x.get("id") == i: return x
def hook(a, s):
    t = time.time(); subprocess.run([B[a], "hook", "prompt"], input=json.dumps({"session_id": "s", "transcript_path": E[a]["HOME"] + "/t.jsonl", "cwd": E[a]["HOME"] + "/app", "prompt": s}), text=True, env=E[a], cwd=E[a]["HOME"] + "/app", capture_output=True); return (time.time() - t) * 1000
def log(a, facts, mb):
    d = lambda o: json.dumps(o, separators=(",", ":")) + "\n"; o = [d({"type": "user", "cwd": "/w", "message": {"role": "user", "content": "please read the notes and tidy up"}})]; n = 0; size = 0
    while size < mb * 1e6 or n == 0:
        t = "\n".join((facts if n == 0 else []) + [line(12) for _ in range(200)]); n += 1
        o += [d({"type": "assistant", "cwd": "/w", "message": {"content": [{"type": "tool_use", "id": f"t{n}", "name": "Read", "input": {"file_path": f"/w/docs/n{n}.md"}}]}}), d({"type": "user", "cwd": "/w", "message": {"content": [{"type": "tool_result", "tool_use_id": f"t{n}", "content": t}]}})]; size += len(t)
    open(E[a]["HOME"] + "/t.jsonl", "w").writelines(o)
def save(a, t): I[a] += 1; q = time.time(); rpc(a, "tools/call", I[a], name="remember", arguments={"text": t}); return (time.time() - q) * 1000
for a in B:
    h = os.path.join(os.path.realpath(work), a); os.makedirs(h + "/app"); os.symlink(os.path.realpath(models), h + "/models"); E[a] = {**os.environ, "HIPPO_HOME": h, "HOME": h, "HIPPO_NAMESPACE": "app"}
    P[a] = subprocess.Popen([B[a], "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=E[a], cwd=h + "/app")
    rpc(a, "initialize", 0, protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "speed", "version": "1"}); rpc(a, "notifications/initialized")
facts = [f"The {line(1)} service keeps its {line(1)} files under {line(1)}/{line(1)} on host {line(1)}.example.com" for _ in range(10)]
for a in B: log(a, facts, .1); hook(a, "hello there, please go on"); [save(a, f) for f in facts]; [save(a, f"Decided by hand: {line(9)}") for _ in range(30)]
for mb in (.1, 1, 8):
    T = {a: [] for a in B}
    for a in B: log(a, [], mb)
    for k in range(20):
        s = f"Service {line(1)} {line(6)} and {line(3)}"
        for a in (list(B) if k % 2 else list(B)[::-1]): T[a].append(save(a, s))
    print(f"remember, transcript {mb} MB, median ms:", {a: round(st.median(v), 1) for a, v in T.items()})
T = {a: [] for a in B}
for k in range(40):
    s = f"where does the {facts[k % 10].split()[1]} service keep its files, and what about {line(2)}?"
    for a in (list(B) if k % 2 else list(B)[::-1]): T[a].append(hook(a, s))
print("prompt hook, median ms:", {a: round(st.median(v), 1) for a, v in T.items()})
I = {a: v + 1 for a, v in I.items()}; print("marked", {a: str(rpc(a, "tools/call", I[a], name="list", arguments={"limit": 200})).count("UNCONFIRMED") for a in B})
for p in P.values(): p.stdin.close(); p.wait()

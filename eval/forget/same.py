"""python3 same.py SAY.json CASES.json WORK MODELS OLD NEW : ordinary messages (`work` and `code` of say.py), ten to a session, through both builds, no agent: the hooks in their order, and for
each message a `recall` of it over the server. Every byte given back, the tool list and the memories stored at the end are compared. Then the prompt hook's time, interleaved."""
import concurrent.futures as cf, json, os, random, shutil, sqlite3, statistics, subprocess, sys, time
say, cases, work, models, *bins = sys.argv[1:7]; work = os.path.realpath(work); d = json.load(open(say)); M = d["work"] + d["code"]; random.Random(1).shuffle(M); S = [s for s in json.load(open(cases)) if s["kind"] != "forget"]
def place(b, u, notes):
    shutil.rmtree(u, ignore_errors=True); os.makedirs(u + "/home"); os.makedirs(u + "/app"); os.symlink(os.path.realpath(models), u + "/home/models"); e = {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": u + "/home"}
    for n in notes: subprocess.run([b, "remember", "--", n], env=e, cwd=u + "/app", capture_output=True, check=True)
    def hook(ev, **k):
        i = json.dumps(dict(session_id="s1", cwd=u + "/app", **k)); t = time.perf_counter(); p = subprocess.run([b, "hook", ev], input=i, text=True, capture_output=True, env=e, cwd=u + "/app"); assert not p.returncode, p.stderr
        return p.stdout, (time.perf_counter() - t) * 1000
    return e, hook
def one(k):
    res = []
    for b in map(os.path.realpath, bins):
        u = f"{work}/{k}"; e, hook = place(b, u, [n["text"] for n in S[k % len(S)]["notes"]]); o = [hook("session-start", source="startup")[0]]; err = open(u + "/err", "w")
        p = subprocess.Popen([b, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err, text=True, env=e, cwd=u + "/app")
        def rpc(i, m, a):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": m, "params": a}) + "\n"); p.stdin.flush()
            while True:
                r = json.loads(p.stdout.readline())
                if r.get("id") == i: return json.dumps(r, sort_keys=True)
        rpc(1, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2"}}); p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n'); o.append(rpc(2, "tools/list", {}))
        def ready(most):
            """The vectors are made in the background: a recall before they are there may order otherwise."""
            q = sqlite3.connect(u + "/home/memory.db", timeout=20); t = time.time()
            while q.execute("select count(*) from memories where superseded_by is null and (enc is null or enc2 is null)").fetchone()[0]: 
                if time.time() - t > most: break
                time.sleep(0.1)
            q.close(); return []
        ready(120)
        for i, m in enumerate(M[10 * k: 10 * k + 10]): o += [hook("prompt", prompt=m)[0]] + ready(2) + [rpc(10 + i, "tools/call", {"name": "recall", "arguments": {"query": m}}), hook("stop", stop_hook_active=False)[0]]
        p.stdin.close(); assert not p.wait(30), open(u + "/err").read(); c = sqlite3.connect(u + "/home/memory.db"); o.append(json.dumps(c.execute("select id, namespace, key, text, cues, superseded_by, source from memories order by id").fetchall())); c.close(); res.append(o); shutil.rmtree(u)
    return [(k, i, a, b) for i, (a, b) in enumerate(zip(*res, strict=True)) if a != b], len(res[0]), sum(map(bool, res[0])), len(json.loads(res[0][-1]))
with cf.ThreadPoolExecutor(3) as ex: Y = list(ex.map(one, range(len(M) // 10)))
bad = [x for y in Y for x in y[0]]; print("sessions", len(Y), "replies compared", sum(y[1] for y in Y), "not empty", sum(y[2] for y in Y), "memories at the end", sum(y[3] for y in Y), "DIFFERENT", len(bad)); [print(x) for x in bad[:5]]
H = [place(os.path.realpath(b), f"{work}/t{n}", [n["text"] for n in S[0]["notes"]])[1] for n, b in enumerate(bins)]; T = [[], []]
for m in M[:100]:
    for n in random.sample((0, 1), 2): T[n].append(H[n]("prompt", prompt=m)[1])
print("prompt hook: median %.1f ms, %.1f ms; median of the paired differences %+.1f ms" % (*map(statistics.median, T), statistics.median(b - a for a, b in zip(*T))))

"""python3 same.py RUN.json SCENARIOS OUT WORK MODELS OLD NEW : point 6. The base runs replayed through both builds with nothing replaced in between, no model: the
hooks in their order, with the transcript as far as it had got, the tool list and every hippo call of the agent. Every byte given back is compared."""
import concurrent.futures as cf, collections, json, os, shutil, subprocess, sys
run, scen, out, work, models, *bins = sys.argv[1:8]; X = {s["name"]: s for s in json.load(open(scen))}; work = os.path.realpath(work)
def mcp(b, env, cwd, calls):
    msgs = [{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "claude-code", "version": "2"}}}, {"jsonrpc": "2.0", "method": "notifications/initialized"}, {"jsonrpc": "2.0", "id": 2, "method": "tools/list"}]
    msgs += [{"jsonrpc": "2.0", "id": 10 + i, "method": "tools/call", "params": {"name": c["tool"].split("__")[-1], "arguments": c["input"]}} for i, c in enumerate(calls)]
    p = subprocess.Popen([b, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, cwd=cwd); o = []
    for m in msgs:
        p.stdin.write(json.dumps(m) + "\n"); p.stdin.flush()
        while "id" in m:
            d = json.loads(p.stdout.readline())
            if d.get("id") == m["id"]: o.append(["mcp", json.dumps(d, sort_keys=True)]); break
    p.stdin.close(); p.wait(20); return o
def one(r):
    s = X[r["name"]]; lines = open(r["dir"] + "/transcript.jsonl").read().split("\n"); typed = []
    for i, l in enumerate(lines):
        d = json.loads(l) if l.strip() else {}
        if d.get("type") == "user" and (d.get("message") or {}).get("content") in (s["first"], s["second"]) : typed.append(i)
    res = []
    for b in bins:
        b = os.path.realpath(b); u = f"{work}/{r['name']}"; shutil.rmtree(u, ignore_errors=True); os.makedirs(u + "/home"); app = u + "/app"
        shutil.copytree(r["dir"] + "/app", app); os.symlink(os.path.realpath(models), u + "/home/models"); env = {"PATH": os.environ["PATH"], "HOME": u, "HIPPO_HOME": u + "/home"}; t = u + "/t.jsonl"; o = []
        for n in s["notes"]: subprocess.run([b, "remember", "--", n], env=env, cwd=app, capture_output=True)
        def hook(ev, **k): o.append([ev, subprocess.run([b, "hook", ev], input=json.dumps(dict(session_id="s1", cwd=app, transcript_path=t, **k)), text=True, capture_output=True, env=env, cwd=app).stdout])
        hook("session-start", source="startup")
        for k, said in enumerate((s["first"], s["second"])):
            open(t, "w").write("\n".join(lines[: typed[k]]) + "\n" if typed[k] else ""); hook("prompt", prompt=said)
            o += mcp(b, env, app, [c for c in r["turns"][k]["calls"] if "hippo" in c["tool"]])
            open(t, "w").write("\n".join(lines[: typed[k + 1]] if k + 1 < len(typed) else lines) + "\n"); hook("stop", stop_hook_active=False)
        res.append(o)
    shutil.rmtree(u); return {"name": r["name"], "typed": len(typed), "out": res}
R = [r for r in json.load(open(run)) if r["arm"] == "base"]
with cf.ThreadPoolExecutor(4) as ex: Y = list(ex.map(one, R))
json.dump(Y, open(out, "w")); same, diff, full = collections.Counter(), [], collections.Counter()
for y in Y:
    assert y["typed"] == 2, y["name"]
    for a, b in zip(*y["out"], strict=True):
        full[a[0]] += bool(a[1])
        if a == b: same[a[0]] += 1
        else: diff.append((y["name"], a, b))
print("projects", len(Y), "same", dict(same), "not empty", dict(full), "different", len(diff)); [print(d) for d in diff[:5]]

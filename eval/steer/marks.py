"""Every question of the sets FILES, asked of two programs by MCP `recall` and by the prompt
hook: where a reply differs, both are written to OUT, and new "superseded by" marks are counted.
    python3 -I eval/steer/marks.py MODELS OLD NEW OUT FILES..."""
import json, os, re, subprocess, sys, tempfile, time
models, old, new, out = sys.argv[1:5]

def store(b, mems):
    d = tempfile.mkdtemp()
    os.makedirs(d + "/h"); os.makedirs(d + "/w"); os.symlink(models, d + "/h/models")
    env = {k: v for k, v in os.environ.items() if not k.startswith(("CLAUDE", "HIPPO"))}
    env.update(HOME=d, USERPROFILE=d, HIPPO_HOME=d + "/h", XDG_CONFIG_HOME=d + "/c", CLAUDE_CONFIG_DIR=d + "/cl", HF_HUB_OFFLINE="1")
    with open(d + "/e.jsonl", "w") as f:
        for i, m in enumerate(mems):
            x = {"namespace": m.get("namespace") or "default", "text": m["text"], "created_at": m.get("created_at") or 1750000000 + i * 9000}
            if m.get("key"): x["key"] = m["key"]
            f.write(json.dumps(x) + "\n")
    r = subprocess.run([b, "import", d + "/e.jsonl"], cwd=d + "/w", env=env, capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    return d, env

def server(b, d, env, ns):
    p = subprocess.Popen([b, "serve"], cwd=d + "/w", env=dict(env, HIPPO_NAMESPACE=ns), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    n = [0]
    def rpc(m, a):
        n[0] += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n[0], "method": m, "params": a}) + "\n"); p.stdin.flush()
        while True:
            r = json.loads(p.stdout.readline())
            if r.get("id") == n[0]: return r
    rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}})
    return p, rpc

res, lat = [], {old: [], new: []}
for f in sys.argv[5:]:
    s = json.load(open(f)); got = {}
    for b in (old, new):
        d, env = store(b, s["memories"]); servers = {}
        for i, q in enumerate(s["queries"]):
            ns = (q.get("namespace") or (q.get("namespaces") or ["default"])[0]); text = q.get("query") or q.get("q") or q.get("text")
            if ns == "global": ns = "default"
            if ns not in servers: servers[ns] = server(b, d, env, ns)
            a = servers[ns][1]("tools/call", {"name": "recall", "arguments": {"query": text}})["result"]["content"][0]["text"]
            t = time.time()
            h = subprocess.run([b, "hook", "prompt"], cwd=d + "/w", env=dict(env, HIPPO_NAMESPACE=ns), text=True, capture_output=True, input=json.dumps({"session_id": f"s{i}", "cwd": d + "/w", "prompt": text})).stdout
            lat[b].append(time.time() - t)
            got.setdefault(i, {"set": f, "ns": ns, "q": text})[b] = [a, h]
        for p, _ in servers.values(): p.stdin.close(); p.wait()
    res += got.values()
mark = re.compile(r"superseded by #\d+")
diff = [r for r in res if r[old] != r[new]]
count = lambda b: [sum(len(mark.findall(r[b][k])) for r in res) for k in (0, 1)]
print(len(res), "questions;", len(diff), "with another reply; marks (recall, hook) old", count(old), "new", count(new))
for b in (old, new):
    l = sorted(lat[b]); print(os.path.basename(b), "hook, middle %.0f ms" % (1000 * l[len(l) // 2]))
json.dump([{"set": r["set"], "ns": r["ns"], "q": r["q"], "old": r[old], "new": r[new]} for r in diff], open(out, "w"), indent=1)

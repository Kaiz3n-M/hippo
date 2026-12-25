"""python3 replay.py BIN OUT WORK MODE FILES... : recorded sessions played through hippo's real hooks and server with HIPPO_LEDGER=MODE
(1, or all: without the condition that hippo showed the value). Words only, no models. FILES are results of eval/passing/live.py or of
eval/mistakes/live.py or eval/agentic/run.py; WORK must not exist. The rule for what is counted is in README.md. OUT holds the values and is not for the repository."""
import concurrent.futures as cf, glob, json, os, re, sqlite3, subprocess, sys
exe, out, work, mode = sys.argv[1:5]; os.makedirs(work); work = os.path.realpath(work)
squash = lambda s: re.sub(r"[^a-z0-9]", "", s.lower())

def sessions(f):
    """[[(what the user said, log)]], one list a session."""
    r = json.load(open(f)); d = os.path.dirname(f) if f.endswith("result.json") else os.path.dirname(r["home"])
    logs = sorted(glob.glob(d + "/logs/call*.jsonl")); S = []
    if "turns" in r:
        turns = [(t["session"], t["said"]) for t in r["turns"]]
    elif "scenario" in r:
        turns = [(i, t["prompt"]) for i, s in enumerate(r["sessions"]) for t in s["calls"]]
    else:
        turns = [(i, t["said"]) for i, s in enumerate(r["sessions"]) for t in (s if isinstance(s, list) else [s])]
    if len(turns) != len(logs): return None
    for (n, said), l in zip(turns, logs):
        if not S or S[-1][0] != n: S.append((n, []))
        S[-1][1].append((said, l))
    return [(r["sessions"][n]["repo"] if "scenario" in r else "app", s) for n, s in S]

def play(j):
    n, f = j; ses = sessions(f)
    if ses is None: return {"file": f, "skipped": True}
    d = f"{work}/{n}"; os.makedirs(d + "/home"); os.makedirs(d + "/app"); db = d + "/home/memory.db"
    env = {**{k: v for k, v in os.environ.items() if not k.startswith(("HIPPO", "CLAUDE"))}, "HIPPO_HOME": d + "/home", "HOME": d, "HIPPO_NO_MODEL": "1", "HIPPO_NAMESPACE": "app", "HIPPO_LEDGER": mode}
    R = {"file": f, "name": os.path.basename(f).split(".")[1] if "/passing/" in f else f.split("/")[-3], "set": "passing" if "/passing/" in f else "mistakes" if "/mistakes/" in f else "agentic", "sessions": [], "wrong": []}
    typed, own, seen = "", "", set()   # an independent, looser reading of who said what
    def rows():
        if not os.path.exists(db): return []
        q = sqlite3.connect(db)
        try: return q.execute("select value, kind, state, origin, memory from ledger where memory is not null").fetchall()
        except sqlite3.OperationalError: return []
        finally: q.close()
    for k, (ns, turns) in enumerate(ses):
        env["HIPPO_NAMESPACE"] = ns
        sid, log = f"s{k}", f"{d}/t{k}.jsonl"; open(log, "w").close(); early = {r[0] for r in rows()}
        T = {"calls": 0, "any": False, "open": False, "open_earlier": False, "questions": [], "saves": 0}; R["sessions"].append(T)
        def write(o): open(log, "a").write(json.dumps(o, separators=(",", ":")) + "\n")
        def hook(ev, **x):
            p = subprocess.run([exe, "hook", ev], input=json.dumps({"session_id": sid, "transcript_path": log, "cwd": d + "/app", **x}), capture_output=True, text=True, env=env, cwd=d + "/app")
            assert p.returncode == 0 and "error" not in p.stderr.lower(), p.stderr
            return p.stdout
        srv = subprocess.Popen([exe, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, cwd=d + "/app"); i = [0]
        def rpc(m, **p):
            i[0] += 1; srv.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i[0], "method": m, "params": p}) + "\n"); srv.stdin.flush()
            while True:
                x = json.loads(srv.stdout.readline())
                if x.get("id") == i[0]: return x
        rpc("initialize", protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "replay", "version": "1"})
        srv.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n'); srv.stdin.flush()
        hook("session-start", source="startup")
        for said, l in turns:
            hook("prompt", prompt=said); write({"type": "user", "message": {"role": "user", "content": said}}); typed += "\n" + said
            for line in open(l):
                try: x = json.loads(line)
                except ValueError: continue
                if x.get("subtype") == "hook_response" and "hippo" in str(x.get("stdout")):
                    write({"type": "attachment", "attachment": {"type": "hook_additional_context", "content": [x["stdout"]]}})
                c = x["message"].get("content") if isinstance(x.get("message"), dict) else None
                if x.get("type") not in ("user", "assistant") or not isinstance(c, list): continue
                c = [y for y in c if y.get("type") in ("tool_use", "tool_result") or y.get("type") == "text" and x["type"] == "assistant"]
                if not c: continue
                write({"type": x["type"], "message": {"role": x["type"], "content": c}})
                for y in c:
                    if y["type"] == "tool_result": seen.add(json.dumps(y.get("content"))); continue
                    if y["type"] == "text": continue
                    if y["name"].endswith("hippo__remember"):
                        before = {r[0]: r[2] for r in rows()}
                        rpc("tools/call", name="remember", arguments={a: b for a, b in y["input"].items() if a not in ("replaces", "expires", "namespace")}); T["saves"] += 1
                        for v, kind, st, o, _ in rows():
                            if st == "open" and before.get(v) != "open":
                                q = squash(v); w = {"value": v, "kind": kind, "origin": o, "typed": q in squash(typed), "wrote": q in squash(own), "text": y["input"].get("text"), "session": k}
                                R["wrong"].append(w)
                    if "hippo" not in y["name"]: own += "\n" + json.dumps(y["input"])
                    if y["name"] not in ("Bash", "Edit", "Write", "MultiEdit"): continue
                    T["calls"] += 1; r = rows(); T["any"] |= bool(r); T["open"] |= any(z[2] == "open" for z in r); T["open_earlier"] |= any(z[2] == "open" and z[0] in early for z in r)
                    was = {z[0]: z for z in r if z[2] == "open"}; a = hook("pre-tool", tool_name=y["name"], tool_input=y["input"])
                    if '"ask"' in a:
                        gone = set(was) - {z[0] for z in rows() if z[2] == "open"}
                        T["questions"].append({"tool": y["name"], "input": y["input"], "values": [list(was[v][:4]) for v in gone], "why": a})
        srv.stdin.close(); srv.wait(); os.path.isdir(d + "/home/sessions") and os.rename(d + "/home/sessions", f"{d}/sessions{k}")  # days lie between sessions
    R["values"] = [list(r) for r in rows()]
    return R
with cf.ThreadPoolExecutor(3) as ex: res = list(ex.map(play, enumerate(sys.argv[5:])))
json.dump(res, open(out, "w"), indent=0); print("runs", len(res), "skipped", sum("skipped" in r for r in res))

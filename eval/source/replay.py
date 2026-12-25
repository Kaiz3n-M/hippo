"""python3 replay.py OUT WORK A=binary B=binary FILES... : every recorded `remember` of live runs, played through two builds with the real hooks and server
(words only, no models): which saves get a mark, whether everything else hippo says is the same byte for byte, and how long `remember` takes.
FILES are results of live.py (here) or of eval/passing/live.py."""
import concurrent.futures as cf, glob, json, os, re, shutil, statistics as st, subprocess, sys, time
out, work, a, b = sys.argv[1:5]; B = dict(x.split("=", 1) for x in (a, b)); shutil.rmtree(work, ignore_errors=True)
CARE = ", never said by the user. Do not rely on it silently: check it, or ask the user"
MARK = re.compile(r" \(UNCONFIRMED: from ([^;)]*?)" + re.escape(CARE) + r"\)|(?<=\()UNCONFIRMED: from ([^;)]*?)" + re.escape(CARE) + "; ")
def sessions(f):
    d = json.load(open(f)); d = d if isinstance(d, list) else [d]; seen = set()
    for r in d:
        if "first" in r:
            k = (r["name"], r["rep"])
            if k in seen: continue
            seen.add(k); yield r["name"], r["first"]
        else:
            logs = sorted(glob.glob(os.path.join(os.path.dirname(r["home"]), "logs", "call*.jsonl")))
            for s in sorted({t["session"] for t in r["turns"]}):
                yield r["name"], [{**t, "log": t.get("log") or logs[i]} for i, t in enumerate(r["turns"]) if t["session"] == s and (t.get("log") or i < len(logs))]
def play(j):
    n, (name, turns) = j; res = {}
    for arm, exe in B.items():
        d = os.path.join(os.path.realpath(work), str(n), "x"); shutil.rmtree(d, ignore_errors=True); os.makedirs(d + "/home"); os.makedirs(d + "/app"); log = d + "/t.jsonl"; open(log, "w").close()
        env = {**os.environ, "HIPPO_HOME": d + "/home", "HOME": d, "HIPPO_NO_MODEL": "1", "HIPPO_NAMESPACE": "app"}; said = []; saves = []
        p = subprocess.Popen([exe, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, env=env, cwd=d + "/app")
        def rpc(m, i=None, **k):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": m, "params": k, **({"id": i} if i is not None else {})}) + "\n"); p.stdin.flush()
            while i is not None:
                x = json.loads(p.stdout.readline())
                if x.get("id") == i: return x
        rpc("initialize", 0, protocolVersion="2025-06-18", capabilities={}, clientInfo={"name": "replay", "version": "1"}); rpc("notifications/initialized"); i = 1
        def write(o): open(log, "a").write(json.dumps(o, separators=(",", ":")) + "\n")  # as Claude Code writes it
        for t in turns:
            said.append(subprocess.run([exe, "hook", "prompt"], input=json.dumps({"session_id": "s", "transcript_path": log, "cwd": d + "/app", "prompt": t["said"]}), capture_output=True, text=True, env=env, cwd=d + "/app").stdout)
            write({"type": "user", "cwd": "", "message": {"role": "user", "content": t["said"]}}); root = None
            for l in open(t["log"]):
                try: x = json.loads(l)
                except ValueError: continue
                root = root or x.get("cwd")
                if x.get("type") not in ("user", "assistant") or not isinstance((x.get("message") or {}).get("content"), list): continue
                c = [y for y in x["message"]["content"] if y.get("type") in ("tool_use", "tool_result", "text")]
                if x["type"] == "user": c = [y for y in c if y["type"] == "tool_result"]
                if c: write({"type": x["type"], "cwd": root, "message": {"role": x["type"], "content": c}})
                for y in c:
                    if y["type"] == "tool_use" and y["name"].endswith("hippo__remember"):
                        q = time.time(); z = rpc("tools/call", i, name="remember", arguments={k: v for k, v in y["input"].items() if k not in ("replaces", "expires")}); i += 1
                        z = json.dumps(z.get("result") or z.get("error")); m = re.search(r"(?:saved|known as) #(\d+)", z)
                        saves.append({"text": y["input"].get("text", ""), "id": m and int(m[1]), "ms": (time.time() - q) * 1000}); said.append(z)
        z = rpc("tools/call", i, name="list", arguments={"limit": 100}); lst = "".join(y.get("text", "") for y in (z.get("result") or {}).get("content", [])); p.stdin.close(); p.wait()
        brief = subprocess.run([exe, "hook", "session-start"], input=json.dumps({"session_id": "s2", "cwd": d + "/app"}), capture_output=True, text=True, env=env, cwd=d + "/app").stdout
        marks = {int(m[1]): (w[1] or w[2]) for l in lst.split("\n") if (m := re.match(r"#(\d+) ", l)) and (w := MARK.search(l))}
        for s in saves: s["mark"] = marks.get(s["id"])
        res[arm] = {"saves": saves, "all": said + [lst, brief]}
    A, Z = res.values(); shutil.rmtree(os.path.dirname(d))
    return {"name": name, "said": "\n".join(t["said"] for t in turns), "saves": Z["saves"], "ms": [[s["ms"] for s in x["saves"]] for x in (A, Z)], "same": A["all"] == Z["all"], "differ": [[x, y] for x, y in zip(A["all"], Z["all"]) if MARK.sub("", x) != MARK.sub("", y)],
            "same_but_marks": [MARK.sub("", x) for x in A["all"]] == [MARK.sub("", x) for x in Z["all"]]}
J = [s for f in sys.argv[5:] for s in sessions(f)]
with cf.ThreadPoolExecutor(3) as ex: R = [r for r in ex.map(play, enumerate(J)) if r]
json.dump(R, open(out, "w"), indent=0); S = [s for r in R for s in r["saves"]]; none = [r for r in R if not any(s["mark"] for s in r["saves"])]
print("sessions", len(R), "saves", len(S), "marked", sum(bool(s["mark"]) for s in S), "| nothing to mark:", len(none), "sessions, byte-identical", sum(r["same"] for r in none), "| others, same but for the mark", sum(r["same_but_marks"] for r in R if r not in none), "of", len(R) - len(none))
print("remember, median / p95 ms:", *(f"{n} {st.median(v):.1f} / {sorted(v)[int(.95 * len(v))]:.1f}" for n, v in zip(B, ([x for r in R for x in r["ms"][k]] for k in (0, 1)))))

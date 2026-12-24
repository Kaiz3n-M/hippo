"""python3 reread.py BIN SESSIONS.json OUT HOME [JOBS] : what `hippo hear` saves of sessions already typed, without an agent (development).
SESSIONS: [{"id", "ns", "mems": [stored before], "typed": [message, ...]}]. HOME: a scratch folder with models/."""
import concurrent.futures as cf, json, os, shutil, sqlite3, subprocess, sys
B, src, out, home = sys.argv[1:5]; S = json.load(open(src))
def one(s):
    h = os.path.join(home, s["id"]); shutil.rmtree(h, ignore_errors=True); os.makedirs(h + "/sessions"); os.symlink(os.path.realpath(home + "/models"), h + "/models")
    env = {**os.environ, "HIPPO_HOME": h, "HIPPO_MODE": "model", "HIPPO_LLM_STAGES": "passing"}
    for m in s["mems"]: subprocess.run([B, "-n", s["ns"], "remember", m], env=env, cwd=h, capture_output=True)
    t = h + "/t.jsonl"; open(t, "w").write("".join(json.dumps({"type": "user", "message": {"role": "user", "content": x}}, separators=(",", ":")) + "\n" for x in s["typed"]))
    zero = {"started": 0, "prompts": 0, "tool_calls": 0, "tool_errors": 0, "signals": [], "signal_at": 0, "nudges": 0, "nudged_at": 0, "offset": 0}
    json.dump({**zero, "ns": s["ns"], "transcript": t, "read_to": 0}, open(h + "/sessions/x.json", "w"))
    r = subprocess.run([B, "hear", "--session", "x"], env=env, cwd=h, capture_output=True, text=True)
    q = sqlite3.connect(h + "/memory.db"); mem = [x[0] for x in q.execute("select text from memories where source='passing'")] if r.returncode == 0 else []; q.close()
    u = json.load(open(h + "/llm-usage.json"))["total"] if os.path.exists(h + "/llm-usage.json") else {}
    return {**s, "found": mem, "said": (r.stdout + r.stderr).strip(), "usage": u}
with cf.ThreadPoolExecutor(int((sys.argv + ["3"])[5])) as ex: R = list(ex.map(one, S))
json.dump(R, open(out, "w"), indent=0, ensure_ascii=False)
print(len(R), "sessions", sum(len(r["found"]) for r in R), "found", sum("failed" in r["said"] and "(0 failed)" not in r["said"] for r in R), "failed, tokens a session %.0f, $%.3f" % (sum(r["usage"].get("tokens_in", 0) + r["usage"].get("tokens_out", 0) for r in R) / len(R), sum(r["usage"].get("usd", 0) for r in R)))

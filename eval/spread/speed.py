#!/usr/bin/env python3
"""speed.py STORE[,STORE] N EXE EXE: median time of a session start with N notes, the programs in turn."""
import json, os, sqlite3, statistics, subprocess, sys, tempfile, time
rows = [json.loads(l)["text"] for s in sys.argv[1].split(",") for l in open(s)]; n = int(sys.argv[2]); exes = sys.argv[3:]
with tempfile.TemporaryDirectory() as h:
    os.makedirs(h + "/w"); env = {"PATH": "/usr/bin:/bin", "HOME": h, "USERPROFILE": h, "HIPPO_HOME": h + "/hippo", "HIPPO_NO_MODEL": "1", "HIPPO_ALL_NOTES": "0", "HIPPO_NAMESPACE": "p"}
    subprocess.run([exes[0], "remember", rows[0]], env=env, cwd=h + "/w", check=True, capture_output=True)
    c = sqlite3.connect(h + "/hippo/memory.db"); cols = [r[1] for r in c.execute("pragma table_info(memories)") if r[1] not in ("id", "text", "uid")]
    has = [r[1] for r in c.execute("pragma table_info(memories)")]; extra = ", uid" if "uid" in has else ""
    for i in range(1, n):
        c.execute(f"INSERT INTO memories (text, {', '.join(cols)}{extra}) SELECT ?, {', '.join(cols)}{', ?' if extra else ''} FROM memories WHERE id = 1", (f"{rows[i % len(rows)]} (No. {i})", *([f"u{i}"] if extra else [])))
    c.commit(); c.close()
    said = json.dumps({"cwd": h + "/w", "session_id": "s", "hook_event_name": "SessionStart", "source": "startup"}); t = {e: [] for e in exes}
    for k in range(31):
        for e in exes:
            a = time.perf_counter(); r = subprocess.run([e, "hook", "session-start"], input=said, capture_output=True, text=True, env=env, cwd=h + "/w", check=True); t[e].append(time.perf_counter() - a)
            assert "<hippo-memory>" in r.stdout
    for e in exes: print(os.path.basename(e), n, "notes: median %.1f ms" % (1000 * statistics.median(t[e][1:])))
